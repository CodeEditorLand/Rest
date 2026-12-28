//! # Compiler::Lifecycle::Watch: rebuild one file whenever it is written
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Options>) -> anyhow::Result<()>`: creates a bounded event
//!   channel with a coalescing overflow and a recursive `notify` watcher over
//!   `Root`, then runs `Loop::Fn` with `Actual::Struct`.
//! - `MUST` fall back to `Poll::Fn` (the dependency-free polling helper) when
//!   the native watcher cannot be created: it snapshots the TypeScript files
//!   under `Root` and feeds the same synthetic create/modify/remove events
//!   through the same coalescing `Delivery` and `Loop` contract.
//! - `MUST` rebuild on a create, a `Modify(Data)` or a rename whose path is a
//!   TypeScript file (`.ts`, `.tsx`, `.mts`, `.cts`) (mechanism: `Loop` asks
//!   `Delivery::Trigger::Paths` for the paths of each event).
//! - Refuses a rebuild that stops the loop: a compile diagnostic is reported
//!   through `tracing::error!` and the watcher keeps listening (mechanism:
//!   `Loop` keeps iterating).
//! - Refuses a build that cannot run: a pipeline failure is reported once and
//!   ends the watcher (mechanism: `Loop` returns `Err`).
//! - Refuses a delivery into a channel nobody reads: a failed send is reported
//!   once and the loop stops (mechanism: `Delivery` sets `Lost` and notifies
//!   `Stop`).
//!
//! ## Limits
//!
//! - A non-TypeScript change (`.ts`/`.tsx`/`.mts`/`.cts` accepted), a remove,
//!   or a change event of another kind is ignored. A create or rename path that
//!   is not a file on disk is not compiled (the old name of a rename).
//! - Watcher creation and watch errors are returned directly (mechanism:
//!   `anyhow::Result`), except that a watcher creation failure falls back to
//!   polling.

pub mod Actual;

pub mod Delivery;

pub mod Loop;

pub mod Poll;

pub mod Rebuild;

/// The `watch` verb's work: recompile a single changed file whenever it is
/// written.
///
/// # Errors
///
/// Returns an error when the native watcher cannot be started on `Root`, or
/// when the loop ends on a pipeline failure; a watcher that cannot be created
/// falls back to polling.
pub async fn Fn(
	Root:PathBuf,

	Options:Configuration::Request::Compile::Struct,
) -> anyhow::Result<()> {

	let (Send, Receive) = mpsc::channel(Delivery::Capacity::Const);

	let Pending = Delivery::Pending::Struct::Fn();

	let Stop = Arc::new(Notify::new());

	let Delivery = Delivery::Struct::Fn(Send, Pending.clone(), Stop.clone());

	use notify::Watcher as _;

	let Watcher = notify::RecommendedWatcher::new(
		{
			let Delivery = Delivery.clone();

			move |Result| {
				Delivery.Deliver(Result);
			}
		},

		notify::Config::default(),
	);

	match Watcher {
		Ok(mut Watcher) => {
			Watcher.watch(Root.as_ref(), notify::RecursiveMode::Recursive)?;

			Loop::Fn(Receive, Pending, Stop, Options, &Actual::Struct).await
		},

		Err(Cause) => {
			tracing::warn!(
				"Watch: native watcher unavailable ({Cause}); polling {}",

				Root.display()
			);

			Poll::Fn(Root, Options, Poll::Interval).await
		},
	}
}

#[cfg(test)]
mod Test {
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

		fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
	}

	/// A rebuild that fails to compile, remembering every file it was asked to
	/// rebuild so a probe can tell listening from stopping.
	struct Broken {
		/// The files the loop asked this rebuild to compile.
		Seen:Arc<Mutex<Vec<String>>>,
	}

	impl Rebuild::Trait for Broken {
		async fn Fn(
			&self,

			Options:crate::Configuration::Request::Compile::Struct,
		) -> Result<(), Failure::Enum> {
			let File = R!(Options
				.Entry
				.first()
				.and_then(|Each| Each.first())
				.cloned()
				|> Default);

			self.Seen.lock().unwrap().push(File.clone());

			Err(Failure::Enum::Diagnostic(vec![Diagnostic::Struct {
				File,

				Cause:"Unexpected token.".to_string(),

				Read:false,
			}]))
		}
	}

	/// A rebuild that succeeds, remembering every file it was asked to rebuild
	/// so a probe can tell a coalesced burst was fully drained.
	struct Recorded {
		/// The files the loop asked this rebuild to compile.
		Seen:Arc<Mutex<Vec<String>>>,
	}

	impl Rebuild::Trait for Recorded {
		async fn Fn(
			&self,

			Options:crate::Configuration::Request::Compile::Struct,
		) -> Result<(), Failure::Enum> {
			let File = R!(Options
				.Entry
				.first()
				.and_then(|Each| Each.first())
				.cloned()
				|> Default);

			self.Seen.lock().unwrap().push(File);

			Ok(())
		}
	}

	/// A rebuild that cannot run at all: there is nothing to compile against.
	struct Unrunnable;

	impl Rebuild::Trait for Unrunnable {
		async fn Fn(
			&self,

			_Options:crate::Configuration::Request::Compile::Struct,
		) -> Result<(), Failure::Enum> {
			Err(Failure::Enum::Pipeline(anyhow::anyhow!(
				"No compilation root was selected."
			)))
		}
	}

	/// A consumer that goes away must be reported, and must end the loop:
	/// continuing to watch a channel nobody reads is a hang that looks healthy.
	#[tokio::test]
	async fn watch_stops_when_consumer_is_gone() {
		let (Send, Receive) =
			tokio::sync::mpsc::channel(Delivery::Capacity::Const);

		let Pending = Delivery::Pending::Struct::Fn();

		let Stop = Arc::new(Notify::new());

		let Delivery =
			Delivery::Struct::Fn(Send, Pending.clone(), Stop.clone());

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
		let (_Sender, Receive) =
			tokio::sync::mpsc::channel(Delivery::Capacity::Const);

		assert!(
			timeout(
				Duration::from_secs(5),

				Loop::Fn(
					Receive,

					Pending,

					Stop.clone(),

					crate::Configuration::Request::Compile::Struct::default(),

					&Actual::Struct,
				),
			)
			.await
			.expect("the watcher kept running after its consumer went away")
			.is_ok(),

			"a gone consumer was reported as a failed watcher"
		);
	}

	/// The same loop must stay parked while its consumer is present: the
	/// probe above only means something if the loop does not always end.
	#[tokio::test]
	async fn watch_keeps_running_while_consumer_is_present() {
		let (Send, Receive) =
			tokio::sync::mpsc::channel(Delivery::Capacity::Const);

		let Pending = Delivery::Pending::Struct::Fn();

		let Stop = Arc::new(Notify::new());

		let Delivery =
			Delivery::Struct::Fn(Send, Pending.clone(), Stop.clone());

		// One event is delivered to a live consumer: not a failure.
		Delivery.Deliver(Event());

		assert!(!Delivery.Lost(), "a delivered event was reported as lost");

		let Running = tokio::spawn(Loop::Fn(
			Receive,

			Pending,

			Stop.clone(),

			crate::Configuration::Request::Compile::Struct::default(),

			&Actual::Struct,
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

		let _Guard = tracing::subscriber::set_default(
			tracing_subscriber::fmt()
				.with_ansi(false)
				.with_writer({
					let Output = Output.clone();

					move || Capture(Output.clone())
				})
				.finish(),
		);

		let (Send, Receive) =
			tokio::sync::mpsc::channel(Delivery::Capacity::Const);

		let Pending = Delivery::Pending::Struct::Fn();

		let Stop = Arc::new(Notify::new());

		let Broken = Broken { Seen:Arc::new(Mutex::new(Vec::new())) };

		let Seen = Broken.Seen.clone();

		// Two writes, then the stop signal: the second write only happens if
		// the first failure left the loop listening.
		let Driver = async {
			Send.send(Write("First.ts")).await.unwrap();

			tokio::time::sleep(Duration::from_millis(50)).await;

			Send.send(Write("Second.ts")).await.unwrap();

			tokio::time::sleep(Duration::from_millis(50)).await;

			Stop.notify_one();
		};

		let (Ended, ()) = timeout(Duration::from_secs(5), async {
			tokio::join!(
				Loop::Fn(
					Receive,

					Pending,

					Stop.clone(),

					crate::Configuration::Request::Compile::Struct::default(),

					&Broken,
				),

				Driver,
			)
		})
		.await
		.expect("the watcher did not end after its stop signal");

		assert!(
			Ended.is_ok(),

			"the watcher ended on a compile error: {Ended:?}"
		);

		assert_eq!(
			Seen.lock().unwrap().clone(),

			vec!["First.ts".to_string(), "Second.ts".to_string()],

			"the watcher stopped listening after a failed rebuild"
		);

		let Reported =
			String::from_utf8(Output.lock().unwrap().clone()).unwrap();

		assert!(
			Reported.contains("First.ts")
				&& Reported.contains("Unexpected token."),

			"the failed rebuild was not reported: {Reported:?}"
		);
	}

	/// A build that cannot run must be reported once and end the loop: every
	/// later write would fail the same way.
	#[tokio::test]
	async fn watch_reports_a_pipeline_failure_and_stops() {
		let Output = Arc::new(Mutex::new(Vec::<u8>::new()));

		let _Guard = tracing::subscriber::set_default(
			tracing_subscriber::fmt()
				.with_ansi(false)
				.with_writer({
					let Output = Output.clone();

					move || Capture(Output.clone())
				})
				.finish(),
		);

		let (Send, Receive) =
			tokio::sync::mpsc::channel(Delivery::Capacity::Const);

		let Pending = Delivery::Pending::Struct::Fn();

		let Stop = Arc::new(Notify::new());

		// No stop signal is ever sent: only the loop itself can end it here.
		Send.send(Write("First.ts")).await.unwrap();

		assert!(
			timeout(
				Duration::from_secs(5),

				Loop::Fn(
					Receive,

					Pending,

					Stop.clone(),

					crate::Configuration::Request::Compile::Struct::default(),

					&Unrunnable,
				),
			)
			.await
			.expect("the watcher kept running although its build cannot run")
			.is_err(),

			"a build that cannot run was reported as a healthy stop"
		);

		let Reported =
			String::from_utf8(Output.lock().unwrap().clone()).unwrap();

		assert!(
			Reported.contains("stopping the watcher"),

			"the failed build was not reported: {Reported:?}"
		);
	}

	/// A burst larger than the bounded queue must not lose a rebuild: the
	/// overflow coalesces into one trigger carrying every distinct `.ts` path.
	#[tokio::test]
	async fn watch_coalesces_a_burst_without_losing_a_file() {
		let (Send, Receive) =
			tokio::sync::mpsc::channel(Delivery::Capacity::Const);

		let Pending = Delivery::Pending::Struct::Fn();

		let Stop = Arc::new(Notify::new());

		let Delivery =
			Delivery::Struct::Fn(Send.clone(), Pending.clone(), Stop.clone());

		// Fill the bounded queue so the next triggers cannot be queued.
		for Index in 0..Delivery::Capacity::Const {
			Send.send(Write(&format!("Fill{Index}.ts"))).await.unwrap();
		}

		// These arrive while the queue is full: they coalesce into Pending,
		// and the repeated path merges into the same event.
		Delivery.Deliver(Write("First.ts"));

		Delivery.Deliver(Write("Second.ts"));

		Delivery.Deliver(Write("First.ts"));

		assert!(
			!Delivery.Lost(),

			"an overflow was reported as a lost consumer"
		);

		let Recorder =
			Arc::new(Recorded { Seen:Arc::new(Mutex::new(Vec::new())) });

		let Seen = Recorder.Seen.clone();

		// The task owns its builder and stop handle so the spawned future is
		// `'static`.
		let Builder = Recorder.clone();

		let TaskStop = Stop.clone();

		let Running = tokio::spawn(async move {
			Loop::Fn(
				Receive,

				Pending,

				TaskStop,

				crate::Configuration::Request::Compile::Struct::default(),

				Builder.as_ref(),
			)
			.await
		});

		// Every queued and coalesced path must be rebuilt exactly once.
		let Expected = Delivery::Capacity::Const + 2;

		let Waited = timeout(Duration::from_secs(5), async {
			loop {
				if Seen.lock().unwrap().len() >= Expected {
					break;
				}

				tokio::time::sleep(Duration::from_millis(5)).await;
			}
		})
		.await;

		Stop.notify_one();

		assert!(
			Waited.is_ok(),

			"the coalesced burst did not rebuild every file: {:?}",

			Seen.lock().unwrap()
		);

		Running
			.await
			.expect("the loop task panicked")
			.expect("the watcher reported a failure");

		let Seen = Seen.lock().unwrap().clone();

		assert_eq!(
			Seen.len(),

			Expected,

			"a file was rebuilt twice or lost: {Seen:?}"
		);

		assert!(Seen.contains(&"First.ts".to_string()));

		assert!(Seen.contains(&"Second.ts".to_string()));
	}

	/// A newly created or renamed TypeScript file is a rebuild trigger; a
	/// removed file and an untyped event are not.
	#[test]
	fn create_and_rename_are_triggers_for_typescript_only() {
		let mut Create = notify::Event::new(notify::EventKind::Create(
			notify::event::CreateKind::File,
		));

		Create.paths = vec![PathBuf::from("New.ts")];

		assert!(
			Delivery::Trigger::Fn(&Create),

			"a created .ts file must trigger a rebuild"
		);

		let mut Rename = notify::Event::new(notify::EventKind::Modify(
			notify::event::ModifyKind::Name(notify::event::RenameMode::Both),
		));

		Rename.paths = vec![PathBuf::from("Old.ts"), PathBuf::from("New.ts")];

		assert!(
			Delivery::Trigger::Fn(&Rename),

			"a renamed .ts file must trigger a rebuild"
		);

		let mut Remove = notify::Event::new(notify::EventKind::Remove(
			notify::event::RemoveKind::File,
		));

		Remove.paths = vec![PathBuf::from("Gone.ts")];

		assert!(
			!Delivery::Trigger::Fn(&Remove),

			"a removed file must not trigger a rebuild"
		);

		assert!(
			!Delivery::Trigger::Fn(&Event().expect("untyped event")),

			"an untyped event must not trigger a rebuild"
		);
	}

	/// A create event rebuilds the new file; the old path of a rename that no
	/// longer exists is skipped instead of failing a rebuild.
	#[tokio::test]
	async fn watch_rebuilds_a_created_file_and_skips_a_vanished_rename_path() {
		let Directory = tempfile::tempdir().expect("temp dir");

		let File = Directory.path().join("New.ts");

		std::fs::write(&File, "export const Value = 1;\n")
			.expect("write new file");

		let (Send, Receive) =
			tokio::sync::mpsc::channel(Delivery::Capacity::Const);

		let Pending = Delivery::Pending::Struct::Fn();

		let Stop = Arc::new(Notify::new());

		let Recorder =
			Arc::new(Recorded { Seen:Arc::new(Mutex::new(Vec::new())) });

		let Seen = Recorder.Seen.clone();

		let mut Created = notify::Event::new(notify::EventKind::Create(
			notify::event::CreateKind::File,
		));

		Created.paths = vec![File.clone()];

		Send.send(Ok(Created)).await.unwrap();

		let mut Renamed = notify::Event::new(notify::EventKind::Modify(
			notify::event::ModifyKind::Name(notify::event::RenameMode::Both),
		));

		Renamed.paths = vec![
			Directory.path().join("Gone.ts"),

			Directory.path().join("AlsoGone.ts"),
		];

		Send.send(Ok(Renamed)).await.unwrap();

		let Builder = Recorder.clone();

		let TaskStop = Stop.clone();

		let Running = tokio::spawn(async move {
			Loop::Fn(
				Receive,

				Pending,

				TaskStop,

				crate::Configuration::Request::Compile::Struct::default(),

				Builder.as_ref(),
			)
			.await
		});

		let Waited = timeout(Duration::from_secs(5), async {
			loop {
				if !Seen.lock().unwrap().is_empty() {
					break;
				}

				tokio::time::sleep(Duration::from_millis(5)).await;
			}
		})
		.await;

		// Give the loop a moment to drain the rename event as well.
		tokio::time::sleep(Duration::from_millis(50)).await;

		Stop.notify_one();

		assert!(Waited.is_ok(), "the created file was not rebuilt");

		Running
			.await
			.expect("the loop task panicked")
			.expect("the watcher reported a failure");

		assert_eq!(
			Seen.lock().unwrap().clone(),

			vec![File.to_string_lossy().to_string()],

			"only the existing created file is rebuilt"
		);
	}

	use std::{
		io::Write,
		path::PathBuf,
		sync::{Arc, Mutex},
		time::Duration,
	};

	use tokio::{sync::Notify, time::timeout};

	use super::{Actual, Delivery, Loop, Rebuild};

	use crate::Compiler::Lifecycle::Run::{Diagnostic, Failure};
}

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use tokio::sync::{Notify, mpsc};

use crate::Configuration;
