//! # Compiler::Watch: rebuild one file whenever it is written
//!
//! ## What this is
//!
//! The watch loop: a recursive watcher over the selected root, and one
//! rebuild of the changed `.ts` file through `Compiler::Run`. This is the
//! `watch` verb's work; `CLI::Dispatch` hands it the same typed options
//! `compile` builds, so a watched rebuild matches the build it follows.
//!
//! ## Why it exists
//!
//! A rebuild must use the same root, pattern, options and output mapping as
//! the build it follows, so the change it produces is the change a full run
//! would produce. Calling the same run with the same options is the only way
//! to guarantee that.
//!
//! ## What it refuses
//!
//! - A changed file of another kind: only a `.ts` path triggers a rebuild.
//! - A rebuild that stops the loop: a file that does not compile is reported
//!   through `tracing::error!` and the watcher keeps listening, because the
//!   next write is another chance to fix it.
//! - A build that cannot run: a failure of the build itself is reported once
//!   and ends the watcher, because every later write would fail the same way
//!   and the user is not waiting for that answer.
//! - A discarded rebuild outcome: the result of a rebuild is classified, never
//!   dropped, so a diagnostic cannot disappear between the build and the user.
//! - A second watcher: one recursive watch over the selected root.
//! - A delivery into a channel nobody reads: `send` on an unbounded channel
//!   fails only when the receiver is gone, so the failure is reported once and
//!   the loop ends instead of watching for a consumer that will never return.

use std::{
	path::PathBuf,
	sync::{
		atomic::{AtomicBool, Ordering},
		Arc,
	},
};

use tokio::sync::{mpsc, Notify};

use crate::{
	Compiler::{Run, Run::Failure},
	Configuration,
};

/// The watcher's half of the event channel: the one thing the notify
/// callback runs.
///
/// ## Why it exists
///
/// A callback cannot await and cannot end the loop, so it needs one place
/// that decides what a failed delivery means. `mpsc::UnboundedSender::send`
/// fails for exactly one reason - the receiver has been dropped - and that is
/// not transient: the consumer is gone, so there is nothing left to watch for.
/// Discarding the error leaves the watcher running against a channel nobody
/// reads, which reports health while every event disappears.
struct Delivery {
	/// The event channel's sending half.
	Send:mpsc::UnboundedSender<notify::Result<notify::Event>>,

	/// Wakes the loop so a failed delivery ends it instead of being waited out.
	Stop:Arc<Notify>,

	/// Set by the first failed delivery: the consumer is gone.
	Lost:Arc<AtomicBool>,
}

impl Delivery {
	/// Build the delivery half around an event channel and its stop signal.
	fn Fn(
		Send:mpsc::UnboundedSender<notify::Result<notify::Event>>,

		Stop:Arc<Notify>,
	) -> Self {
		Self { Send, Stop, Lost:Arc::new(AtomicBool::new(false)) }
	}

	/// Hand one watcher result to the consumer, or report and end the loop.
	fn Deliver(&self, Result:notify::Result<notify::Event>) {
		match self.Send.send(Result) {
			Ok(()) => {},

			Err(Cause) => {
				// One report for one dead consumer: every later event fails
				// for the same reason, and a loop that cannot deliver must not
				// keep pretending it is watching.
				match self.Lost.swap(true, Ordering::SeqCst) {
					false => {
						tracing::error!(
							"Watch: consumer gone, stopping the watcher: {}",
							Cause
						);
					},

					true => {},
				}

				self.Stop.notify_one();
			},
		}
	}

	/// Whether a delivery has failed: the consumer is gone.
	fn Lost(&self) -> bool {
		self.Lost.load(Ordering::SeqCst)
	}
}

/// One rebuild of one changed file.
///
/// ## Why it exists
///
/// The loop's only external dependency is the build itself. Naming it as a
/// trait lets a probe hand the loop a scripted outcome - a compile error, a
/// build that cannot run - so the loop's handling of each is measured without
/// a compiler, a source tree or a real watcher.
trait Rebuild: Sync {
	/// Rebuild one changed file and say what happened.
	fn Fn(
		&self,
		Options:Configuration::Compile::Struct,
	) -> impl std::future::Future<Output = Result<(), Failure>> + Send;
}

/// The rebuild the watcher really runs: the same build `compile` runs.
struct Actual;

impl Rebuild for Actual {
	async fn Fn(
		&self,
		Options:Configuration::Compile::Struct,
	) -> Result<(), Failure> {
		// The per-file diagnostics come back in the failure, so the loop is
		// the one place that decides how they are reported.
		Run::Attempt(Options, false, |_| {}).await
	}
}

/// The watch loop: one rebuild per write, until the consumer is gone or the
/// build itself cannot run.
///
/// ## What it refuses
///
/// - A wait on a channel that cannot deliver: a failed delivery means the
///   consumer has left, so the stop signal ends the loop instead of parking it
///   on a queue nobody will read.
/// - A dropped rebuild outcome: a diagnostic is reported and the loop keeps
///   listening, while a build that cannot run is reported once and ends it.
async fn Loop<Build: Rebuild>(
	mut Receive:mpsc::UnboundedReceiver<notify::Result<notify::Event>>,

	Stop:Arc<Notify>,

	Options:Configuration::Compile::Struct,

	Builder:&Build,
) -> anyhow::Result<()> {
	loop {
		let Maybe = tokio::select! {
			// A failed delivery is the consumer leaving: nothing is reading,
			// so there is nothing left to watch for.
			_ = Stop.notified() => break,

			Maybe = Receive.recv() => Maybe,
		};

		match Maybe {
			Some(Result) => {
				match Result {
					Ok(Event) => {
						match Event.kind {
							notify::EventKind::Modify(
								notify::event::ModifyKind::Data(_),
							) => {
								for Path in Event.paths {
									match Path
										.extension()
										.is_some_and(|Each| Each == "ts")
									{
										true => {
											let Options =
										Configuration::Compile::Struct {
											Entry:vec![vec![
												Path.to_string_lossy()
													.to_string(),
											]],
											..Options.clone()
										};

											match Builder.Fn(Options).await {
												// The source did not compile:
												// the user is waiting for this
												// answer, so it is reported and
												// the loop keeps listening.
												Err(Failure::Diagnostic(
													All,
												)) => {
													for Each in All {
														tracing::error!(
															"Watch: {}",
															Each
														);
													}
												},

												// The build itself cannot run.
												// Every later write would fail
												// the same way, so it is
												// reported once and the loop
												// ends instead of repeating it.
												Err(Failure::Pipeline(
													Cause,
												)) => {
													tracing::error!(
														"Watch: rebuild could not run, stopping the watcher: {Cause}"
													);

													return Err(Cause);
												},

												Ok(()) => {},
											}
										},

										false => {},
									}
								}
							},

							_ => {},
						}
					},

					Err(Cause) => {
						tracing::error!("Watch error: {:?}", Cause);
					},
				}
			},

			None => {
				break;
			},
		}
	}

	Ok(())
}

/// The `watch` verb's work: recompile a single changed file whenever it is
/// written.
pub async fn Fn(
	Root:PathBuf,

	Options:Configuration::Compile::Struct,
) -> anyhow::Result<()> {
	let (Send, Receive) = mpsc::unbounded_channel();

	let Stop = Arc::new(Notify::new());

	let Delivery = Delivery::Fn(Send, Stop.clone());

	let mut Watcher = notify::RecommendedWatcher::new(
		move |Result| {
			Delivery.Deliver(Result);
		},
		notify::Config::default(),
	)?;

	use notify::Watcher as _;

	Watcher.watch(Root.as_ref(), notify::RecursiveMode::Recursive)?;

	Loop(Receive, Stop, Options, &Actual).await
}

#[cfg(test)]
mod Test {
	use std::{
		io::Write,
		path::PathBuf,
		sync::{
			Arc,
			Mutex,
		},
		time::Duration,
	};

	use tokio::{sync::Notify, time::timeout};

	use super::{Actual, Delivery, Loop, Rebuild};

	use crate::Compiler::Run::{Diagnostic, Failure};

	/// A change event of no particular kind: the loop ignores it, so a probe
	/// built on it measures delivery and nothing else.
	fn Event() -> notify::Result<notify::Event> {
		Ok(notify::Event::new(notify::EventKind::Any))
	}

	/// A write of one `.ts` file: the one event that triggers a rebuild.
	fn Write(Path:&str) -> notify::Result<notify::Event> {
		let mut Event = notify::Event::new(notify::EventKind::Modify(
			notify::event::ModifyKind::Data(notify::event::DataChange::Any),
		));

		Event.paths = vec![PathBuf::from(Path)];

		Ok(Event)
	}

	/// A place for the loop's reports to land, so a probe can read them.
	#[derive(Clone)]
	struct Capture(Arc<Mutex<Vec<u8>>>);

	impl Write for Capture {
		fn write(&mut self, Buffer:&[u8]) -> std::io::Result<usize> {
			self.0.lock().unwrap().extend_from_slice(Buffer);

			Ok(Buffer.len())
		}

		fn flush(&mut self) -> std::io::Result<()> {
			Ok(())
		}
	}

	/// A rebuild that fails to compile, remembering every file it was asked to
	/// rebuild so a probe can tell listening from stopping.
	struct Broken {
		/// The files the loop asked this rebuild to compile.
		Seen:Arc<Mutex<Vec<String>>>,
	}

	impl Rebuild for Broken {
		async fn Fn(
			&self,
			Options:crate::Configuration::Compile::Struct,
		) -> Result<(), Failure> {
			let File = Options
				.Entry
				.first()
				.and_then(|Each| Each.first())
				.cloned()
				.unwrap_or_default();

			self.Seen.lock().unwrap().push(File.clone());

			Err(Failure::Diagnostic(vec![Diagnostic {
				File,

				Cause:"Unexpected token.".to_string(),

				Read:false,
			}]))
		}
	}

	/// A rebuild that cannot run at all: there is nothing to compile against.
	struct Unrunnable;

	impl Rebuild for Unrunnable {
		async fn Fn(
			&self,
			_Options:crate::Configuration::Compile::Struct,
		) -> Result<(), Failure> {
			Err(Failure::Pipeline(anyhow::anyhow!(
				"No compilation root was selected."
			)))
		}
	}

	/// A consumer that goes away must be reported, and must end the loop:
	/// continuing to watch a channel nobody reads is a hang that looks healthy.
	#[tokio::test]
	async fn watch_stops_when_consumer_is_gone() {
		let (Send, Receive) = tokio::sync::mpsc::unbounded_channel();

		let Stop = Arc::new(Notify::new());

		let Delivery = Delivery::Fn(Send, Stop.clone());

		// The consumer goes away while the watcher is still running.
		drop(Receive);

		// The next event cannot be delivered; that is reported, not swallowed.
		Delivery.Deliver(Event());

		assert!(
			Delivery.Lost(),
			"a delivery to a gone consumer was not reported"
		);

		// The loop must end on that report. Its channel stays open below, so
		// only the stop signal can end it: a closed channel would end it for
		// the wrong reason.
		let (_Sender, Receive) = tokio::sync::mpsc::unbounded_channel();

		let Ended = timeout(
			Duration::from_secs(5),
			Loop(
				Receive,
				Stop.clone(),
				crate::Configuration::Compile::Struct::default(),
				&Actual,
			),
		)
		.await
		.expect("the watcher kept running after its consumer went away");

		assert!(
			Ended.is_ok(),
			"a gone consumer was reported as a failed watcher"
		);
	}

	/// The same loop must stay parked while its consumer is present: the
	/// probe above only means something if the loop does not always end.
	#[tokio::test]
	async fn watch_keeps_running_while_consumer_is_present() {
		let (Send, Receive) = tokio::sync::mpsc::unbounded_channel();

		let Stop = Arc::new(Notify::new());

		let Delivery = Delivery::Fn(Send, Stop.clone());

		// One event is delivered to a live consumer: not a failure.
		Delivery.Deliver(Event());

		assert!(!Delivery.Lost(), "a delivered event was reported as lost");

		let Running = tokio::spawn(Loop(
			Receive,
			Stop.clone(),
			crate::Configuration::Compile::Struct::default(),
			&Actual,
		));

		timeout(Duration::from_millis(250), Running)
			.await
			.err()
			.expect("the watcher stopped although its consumer is present");
	}

	/// A rebuild that fails to compile must be reported and must not stop the
	/// watcher: the user is waiting for the diagnostic, and the next write is
	/// another chance to fix it.
	#[tokio::test]
	async fn watch_reports_a_compile_error_and_keeps_listening() {
		let Output = Arc::new(Mutex::new(Vec::<u8>::new()));

		let Subscriber = tracing_subscriber::fmt()
			.with_ansi(false)
			.with_writer({
				let Output = Output.clone();

				move || Capture(Output.clone())
			})
			.finish();

		let _Guard = tracing::subscriber::set_default(Subscriber);

		let (Send, Receive) = tokio::sync::mpsc::unbounded_channel();

		let Stop = Arc::new(Notify::new());

		let Broken = Broken { Seen:Arc::new(Mutex::new(Vec::new())) };

		let Seen = Broken.Seen.clone();

		// Two writes, then the stop signal: the second write only happens if
		// the first failure left the loop listening.
		let Driver = async {
			Send.send(Write("First.ts")).unwrap();

			tokio::time::sleep(Duration::from_millis(50)).await;

			Send.send(Write("Second.ts")).unwrap();

			tokio::time::sleep(Duration::from_millis(50)).await;

			Stop.notify_one();
		};

		let (Ended, ()) = timeout(
			Duration::from_secs(5),
			async {
				tokio::join!(
					Loop(
						Receive,
						Stop.clone(),
						crate::Configuration::Compile::Struct::default(),
						&Broken,
					),
					Driver,
				)
			},
		)
		.await
		.expect("the watcher did not end after its stop signal");

		assert!(
			Ended.is_ok(),
			"the watcher ended on a compile error: {Ended:?}"
		);

		let Seen = Seen.lock().unwrap().clone();

		assert_eq!(
			Seen,
			vec!["First.ts".to_string(), "Second.ts".to_string()],
			"the watcher stopped listening after a failed rebuild"
		);

		let Reported = String::from_utf8(Output.lock().unwrap().clone()).unwrap();

		assert!(
			Reported.contains("First.ts") && Reported.contains("Unexpected token."),
			"the failed rebuild was not reported: {Reported:?}"
		);
	}

	/// A build that cannot run must be reported once and end the loop: every
	/// later write would fail the same way.
	#[tokio::test]
	async fn watch_reports_a_pipeline_failure_and_stops() {
		let Output = Arc::new(Mutex::new(Vec::<u8>::new()));

		let Subscriber = tracing_subscriber::fmt()
			.with_ansi(false)
			.with_writer({
				let Output = Output.clone();

				move || Capture(Output.clone())
			})
			.finish();

		let _Guard = tracing::subscriber::set_default(Subscriber);

		let (Send, Receive) = tokio::sync::mpsc::unbounded_channel();

		let Stop = Arc::new(Notify::new());

		// No stop signal is ever sent: only the loop itself can end it here.
		Send.send(Write("First.ts")).unwrap();

		let Outcome = timeout(
			Duration::from_secs(5),
			Loop(
				Receive,
				Stop.clone(),
				crate::Configuration::Compile::Struct::default(),
				&Unrunnable,
			),
		)
		.await
		.expect("the watcher kept running although its build cannot run");

		assert!(
			Outcome.is_err(),
			"a build that cannot run was reported as a healthy stop"
		);

		let Reported = String::from_utf8(Output.lock().unwrap().clone()).unwrap();

		assert!(
			Reported.contains("stopping the watcher"),
			"the failed build was not reported: {Reported:?}"
		);
	}
}
