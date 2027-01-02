//! # Compiler::Lifecycle::Watch: rebuild one file whenever it is written
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Options>) -> anyhow::Result<()>`: opens one shared `Scope`
//!   over a `Hosted::Watch::Session::Session` (`Hosted::Debounce::Options::Options`: zero delay,
//!   bounded pending paths), attaches a recursive `notify` watcher whose
//!   callback maps each raw event through `Adapter::Events` and submits it to
//!   the shared session, then runs `Loop::Fn` over that scope and
//!   `Actual::WatchActual`.
//! - `MUST` fall back to `Poll::Fn` (the dependency-free polling helper) when
//!   the native watcher cannot be created: it snapshots the TypeScript files
//!   under `Root` and submits the same synthetic create/modify/remove events to
//!   the shared `Hosted::Watch::Session::Session` and `Loop` contract.
//! - `MUST` rebuild on a create, a `Modify(Data)` or a rename whose path is a
//!   TypeScript file (`.ts`, `.tsx`, `.mts`, `.cts`) (mechanism: `Adapter` maps
//!   the raw event and `Loop` asks `Adapter::Rebuilds`).
//! - `MUST` keep pending watch work, per-path coalescing, bounded capacity
//!   (drop-newest, no eviction), the shared skip predicate
//!   (`Hosted::Watch::Ignore::Default`) and generation-checked ticks in
//!   `Hosted::Watch::Session::Session`, and timer ticks in `Hosted::Debounce::Timer::Timer`
//!   (mechanism: `Scope` + `Loop`); no bespoke queue, coalescing slot, channel
//!   or timer remains in this module.
//! - Refuses a rebuild that stops the loop: a compile diagnostic is reported
//!   through `tracing::error!` and the watcher keeps listening (mechanism:
//!   `Loop` keeps iterating).
//! - Refuses a build that cannot run: a pipeline failure is reported once and
//!   ends the watcher (mechanism: `Loop` returns `Err`).
//! - `MUST` stop the polling task when the shared scope is disposed: a disposed
//!   session makes `Submit` return `Closed` and wakes the loop (mechanism:
//!   `Scope::Dispose` + `Loop`/`Poll` closed checks).
//!
//! ## Limits
//!
//! - A non-TypeScript change (`.ts`/`.tsx`/`.mts`/`.cts` accepted), a remove,
//!   or a change event of another kind is ignored. A create or rename path that
//!   is not a file on disk is not compiled (the old name of a rename).
//! - The shared skip predicate ignores default build and metadata segments
//!   (`target`, `node_modules`, `.git/objects`, `dist`, `.cache`, ...); a
//!   TypeScript change under those segments is not rebuilt.
//! - Pending work is bounded to `Pending_Capacity` distinct paths; a burst
//!   beyond that drops the newest path (`Submit_Outcome::Full`) without
//!   evicting pending paths. Duplicate writes to one pending path coalesce to
//!   the latest kind.
//! - Watcher creation and watch errors are returned directly (mechanism:
//!   `anyhow::Result`), except that a watcher creation failure falls back to
//!   polling.

pub mod Actual;

pub mod Adapter;

pub mod Loop;

pub mod Poll;

pub mod Rebuild;

pub mod Scope;

/// Maximum distinct changed paths pending in one watch burst.
pub(crate) const Pending_Capacity: usize = 1024;

/// Shared debounce options for the compiler watcher: zero delay (rebuild on
/// the next tick) with bounded per-path coalescing.
pub(crate) fn Debounce_Options() -> Hosted::Debounce::Options::Options {
	Hosted::Debounce::Options::Options::New(std::time::Duration::ZERO, Pending_Capacity)
}

/// The `watch` verb's work: recompile a single changed file whenever it is
/// written.
///
/// # Errors
///
/// Returns an error when the native watcher cannot be started on `Root`, or
/// when the loop ends on a pipeline failure; a watcher that cannot be created
/// falls back to polling.
pub async fn Fn(
	Root: PathBuf,

	Options: Configuration::Request::Compile::RequestCompileRow,
) -> anyhow::Result<()> {
	let Shared = Scope::WatchScopeRow::New(Debounce_Options());

	use notify::Watcher as _;

	let Watcher = notify::RecommendedWatcher::new(
		{
			let Shared = Shared.clone();

			move |Result| {
				match Result {
					Ok(Event) => {
						for Each in Adapter::Events(&Event) {
							let _ = Shared.Submit(Each);
						}
					},

					Err(Cause) => {
						tracing::error!("Watch error: {:?}", Cause);
					},
				}
			}
		},
		notify::Config::default(),
	);

	match Watcher {
		Ok(mut Watcher) => {
			Watcher.watch(Root.as_ref(), notify::RecursiveMode::Recursive)?;

			Loop::Fn(Shared, Options, &Actual::WatchActual).await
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
	/// A place for the loop's reports to land, so a probe can read them.
	#[derive(Clone)]
	struct Capture(Arc<Mutex<Vec<u8>>>);

	impl Write for Capture {
		fn write(&mut self, Buffer: &[u8]) -> std::io::Result<usize> {
			self.0.lock().unwrap().extend_from_slice(Buffer);

			Ok(Buffer.len())
		}

		fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
	}

	/// A rebuild that fails to compile, remembering every file it was asked to
	/// rebuild so a probe can tell listening from stopping.
	struct Broken {
		/// The files the loop asked this rebuild to compile.
		Seen: Arc<Mutex<Vec<String>>>,
	}

	impl Rebuild::WatchRebuild for Broken {
		async fn Fn(
			&self,

			Options: crate::Configuration::Request::Compile::RequestCompileRow,
		) -> Result<(), Failure::RunFailure> {
			let File = R!(Options
				.Entry
				.first()
				.and_then(|Each| Each.first())
				.cloned()
				|> Default);

			self.Seen.lock().unwrap().push(File.clone());

			Err(Failure::RunFailure::Diagnostic(vec![
				Diagnostic::RunDiagnostic {
					File,

					Cause: "Unexpected token.".to_string(),

					Read: false,
				},
			]))
		}
	}

	/// A rebuild that succeeds, remembering every file it was asked to rebuild
	/// so a probe can tell a coalesced burst was fully drained.
	struct Recorded {
		/// The files the loop asked this rebuild to compile.
		Seen: Arc<Mutex<Vec<String>>>,
	}

	impl Rebuild::WatchRebuild for Recorded {
		async fn Fn(
			&self,

			Options: crate::Configuration::Request::Compile::RequestCompileRow,
		) -> Result<(), Failure::RunFailure> {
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

	impl Rebuild::WatchRebuild for Unrunnable {
		async fn Fn(
			&self,

			_Options: crate::Configuration::Request::Compile::RequestCompileRow,
		) -> Result<(), Failure::RunFailure> {
			Err(Failure::RunFailure::Pipeline(anyhow::anyhow!(
				"No compilation root was selected."
			)))
		}
	}

	/// A disposed scope must end the loop: continuing to watch a session nobody
	/// reads is a hang that looks healthy.
	#[tokio::test]
	async fn watch_stops_when_session_is_disposed() {
		let Scope = Scope::WatchScopeRow::New(Debounce_Options());

		Scope.Dispose();

		assert!(
			timeout(
				Duration::from_secs(5),

				Loop::Fn(
					Scope.clone(),

					crate::Configuration::Request::Compile::RequestCompileRow::default(),

					&Actual::WatchActual,
				),
			)
			.await
			.expect("the watcher kept running after its session was disposed")
			.is_ok(),

			"a disposed session was reported as a failed watcher"
		);

		assert_eq!(
			Scope.Submit(Watch_Event {
				Path: PathBuf::from("A.ts"),
				Kind: Kind::Modify,
			}),
			Hosted::Watch::Submit_Outcome::Submit_Outcome::Closed,
			"a disposed session must refuse later events"
		);
	}

	/// The same loop must stay parked while its session is open: the probe
	/// above only means something if the loop does not always end.
	#[tokio::test]
	async fn watch_keeps_running_while_session_is_open() {
		let Scope = Scope::WatchScopeRow::New(Debounce_Options());

		let Running_Scope = Scope.clone();

		let Running = tokio::spawn(async move {
			Loop::Fn(
				Running_Scope,

				crate::Configuration::Request::Compile::RequestCompileRow::default(),

				&Actual::WatchActual,
			)
			.await
		});

		tokio::time::sleep(Duration::from_millis(250)).await;

		assert!(
			!Running.is_finished(),
			"the watcher stopped although its session is open"
		);

		Scope.Dispose();

		assert!(
			timeout(Duration::from_secs(5), Running)
				.await
				.expect(
					"the watcher did not stop after its session was disposed"
				)
				.expect("the loop task panicked")
				.is_ok(),
			"a disposed session was reported as a failed watcher"
		);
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

		let Scope = Scope::WatchScopeRow::New(Debounce_Options());

		let Broken = Broken { Seen: Arc::new(Mutex::new(Vec::new())) };

		let Seen = Broken.Seen.clone();

		let Driver_Scope = Scope.clone();

		let Driver_Seen = Broken.Seen.clone();

		// Two writes, then dispose: the second write only happens if the first
		// failure left the loop listening.
		let Driver = async move {
			Driver_Scope.Submit(Watch_Event {
				Path: PathBuf::from("First.ts"),
				Kind: Kind::Modify,
			});

			let First = timeout(Duration::from_secs(5), async {
				loop {
					if !Driver_Seen.lock().unwrap().is_empty() {
						break;
					}

					tokio::time::sleep(Duration::from_millis(5)).await;
				}
			})
			.await;

			assert!(First.is_ok(), "the first write was not rebuilt");

			Driver_Scope.Submit(Watch_Event {
				Path: PathBuf::from("Second.ts"),
				Kind: Kind::Modify,
			});

			let Second = timeout(Duration::from_secs(5), async {
				loop {
					if Driver_Seen.lock().unwrap().len() >= 2 {
						break;
					}

					tokio::time::sleep(Duration::from_millis(5)).await;
				}
			})
			.await;

			assert!(
				Second.is_ok(),
				"the watcher stopped listening after a failed rebuild"
			);

			Driver_Scope.Dispose();
		};

		let (Ended, ()) = timeout(Duration::from_secs(5), async {
			tokio::join!(
				Loop::Fn(
					Scope.clone(),

					crate::Configuration::Request::Compile::RequestCompileRow::default(),

					&Broken,
				),

				Driver,
			)
		})
		.await
		.expect("the watcher did not end after its session was disposed");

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

		let Scope = Scope::WatchScopeRow::New(Debounce_Options());

		// No dispose is ever sent: only the loop itself can end it here.
		Scope.Submit(Watch_Event {
			Path: PathBuf::from("First.ts"),
			Kind: Kind::Modify,
		});

		assert!(
			timeout(
				Duration::from_secs(5),

				Loop::Fn(
					Scope.clone(),

					crate::Configuration::Request::Compile::RequestCompileRow::default(),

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

	/// A burst larger than the old event queue must not lose a rebuild while it
	/// fits the shared session's bounded pending capacity: duplicate paths
	/// coalesce and every distinct path is rebuilt once.
	#[tokio::test]
	async fn watch_coalesces_a_burst_without_losing_a_file() {
		let Scope = Scope::WatchScopeRow::New(Debounce_Options());

		let Count = 64usize;

		for Index in 0..Count {
			assert_eq!(
				Scope.Submit(Watch_Event {
					Path: PathBuf::from(format!("Fill{Index}.ts")),
					Kind: Kind::Modify,
				}),
				Hosted::Watch::Submit_Outcome::Submit_Outcome::Accepted
			);
		}

		Scope.Submit(Watch_Event {
			Path: PathBuf::from("First.ts"),
			Kind: Kind::Modify,
		});

		Scope.Submit(Watch_Event {
			Path: PathBuf::from("Second.ts"),
			Kind: Kind::Modify,
		});

		Scope.Submit(Watch_Event {
			Path: PathBuf::from("First.ts"),
			Kind: Kind::Modify,
		});

		let Recorder =
			Arc::new(Recorded { Seen: Arc::new(Mutex::new(Vec::new())) });

		let Seen = Recorder.Seen.clone();

		let Builder = Recorder.clone();

		let Running_Scope = Scope.clone();

		let Running = tokio::spawn(async move {
			Loop::Fn(
				Running_Scope,

				crate::Configuration::Request::Compile::RequestCompileRow::default(),

				Builder.as_ref(),
			)
			.await
		});

		let Expected = Count + 2;

		let Waited = timeout(Duration::from_secs(5), async {
			loop {
				if Seen.lock().unwrap().len() >= Expected {
					break;
				}

				tokio::time::sleep(Duration::from_millis(5)).await;
			}
		})
		.await;

		Scope.Dispose();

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

	/// A newly created file is rebuilt; the old path of a rename that no longer
	/// exists is skipped instead of failing a rebuild.
	#[tokio::test]
	async fn watch_rebuilds_a_created_file_and_skips_a_vanished_rename_path() {
		let Directory = tempfile::tempdir().expect("temp dir");

		let File = Directory.path().join("New.ts");

		std::fs::write(&File, "export const Value = 1;\n")
			.expect("write new file");

		let Scope = Scope::WatchScopeRow::New(Debounce_Options());

		let Recorder =
			Arc::new(Recorded { Seen: Arc::new(Mutex::new(Vec::new())) });

		let Seen = Recorder.Seen.clone();

		assert_eq!(
			Scope
				.Submit(Watch_Event { Path: File.clone(), Kind: Kind::Create }),
			Hosted::Watch::Submit_Outcome::Submit_Outcome::Accepted
		);

		Scope.Submit(Watch_Event {
			Path: Directory.path().join("Gone.ts"),
			Kind: Kind::Rename,
		});

		Scope.Submit(Watch_Event {
			Path: Directory.path().join("AlsoGone.ts"),
			Kind: Kind::Rename,
		});

		let Builder = Recorder.clone();

		let Running_Scope = Scope.clone();

		let Running = tokio::spawn(async move {
			Loop::Fn(
				Running_Scope,

				crate::Configuration::Request::Compile::RequestCompileRow::default(),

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

		// Give the loop a moment to drain the rename events as well.
		tokio::time::sleep(Duration::from_millis(50)).await;

		Scope.Dispose();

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

	use tokio::time::timeout;
	use Hosted::Watch::{Event::Event as Watch_Event, Kind::Kind};

	use super::{Actual, Debounce_Options, Loop, Rebuild, Scope};
	use crate::Compiler::Lifecycle::Run::{Diagnostic, Failure};
}

use std::path::PathBuf;

use crate::Configuration;
