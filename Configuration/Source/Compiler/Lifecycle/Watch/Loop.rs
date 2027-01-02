//! # Compiler::Lifecycle::Watch::Loop: the rebuild loop over Hosted::Watch::Session::Session
//!
//! ## Contract
//!
//! - `Fn(Scope, Options, Builder) -> anyhow::Result<()>`: owns one
//!   `Hosted::Debounce::Timer::Timer`, waits for the shared `Hosted::Watch::Session::Session`
//!   wake signal, ticks the session with the armed generation, and rebuilds
//!   once per ready TypeScript path the notify adapter says to rebuild.
//! - `MUST` use the shared `Hosted::Watch::Session::Session` for pending work, per-path
//!   coalescing, bounded capacity (drop-newest, no eviction), the shared skip
//!   predicate and generation-checked ticks, and `Hosted::Debounce::Timer::Timer` for
//!   the tick timer; this module owns no second queue, slot, channel or timer.
//! - `MUST` keep listening after a compile error:
//!   `Failure::RunFailure::Diagnostic` is logged per diagnostic and the loop
//!   continues (mechanism: `match`).
//! - `MUST` end when the shared session is disposed (`Is_Closed`/`Tick`
//!   returning `Closed`), returning `Ok(())`; `Scope::Dispose` wakes the loop.
//! - `MUST` drain every ready event in the session's ascending path order
//!   before re-arming, and re-arm from `Session::Arm_After` after every
//!   accepted tick or wake so pending paths are never left without a timer.
//! - Refuses a build that cannot run: `Failure::RunFailure::Pipeline` is logged
//!   once and returned as `Err` (mechanism: `match`/`Result`).
//!
//! ## Limits
//!
//! - A `Remove` or non-TypeScript event is drained and ignored; a create or
//!   rename path is rebuilt only while it is a file on disk (mechanism:
//!   `Adapter::Rebuilds`), so the old name of a rename is not compiled and a
//!   remove does not delete compiled output.
//! - A watcher error is logged by the notify adapter callback and does not end
//!   the loop.
//! - Rebuild order within one ready batch is the session's ascending path
//!   order; rebuilds are sequential (`Builder.Fn(...).await`).

/// The watch loop: one rebuild per ready path, until the session is disposed
/// or the build itself cannot run.
///
/// # Errors
///
/// Returns the pipeline cause when a rebuild fails with
/// `Failure::RunFailure::Pipeline`; compile diagnostics are logged and do not
/// end the loop.
pub(crate) async fn Fn<Build: Rebuild::WatchRebuild>(
	Scope: super::Scope::WatchScopeRow,

	Options: Configuration::Request::Compile::RequestCompileRow,

	Builder: &Build,
) -> anyhow::Result<()> {
	let Wake = Scope.Wake();

	let mut Timer = Hosted::Debounce::Timer::Timer::New();

	loop {
		let Arm = {
			let Session = Scope.Lock();

			if Session.Is_Closed() {
				break;
			}

			Session.Arm_After()
		};

		match Arm {
			Some(Arm) => {
				let Wake = Wake.clone();

				Timer.Arm(Arm.Delay, Arm.Generation, move |_Generation| {
					Wake.notify_one();
				});
			},

			None => {
				Timer.Disarm();
			},
		}

		Wake.notified().await;

		let Events = {
			let mut Session = Scope.Lock();

			if Session.Is_Closed() {
				break;
			}

			match Arm {
				Some(Arm) => {
					match Session.Tick(Arm.Generation) {
						Hosted::Watch::Tick_Outcome::Tick_Outcome::Ready { Events } => Events,

						Hosted::Watch::Tick_Outcome::Tick_Outcome::Pending
						| Hosted::Watch::Tick_Outcome::Tick_Outcome::Stale => continue,

						Hosted::Watch::Tick_Outcome::Tick_Outcome::Closed => break,
					}
				},

				None => continue,
			}
		};

		for Event in Events {
			if !Adapter::Rebuilds(&Event) {
				continue;
			}

			let Options = Configuration::Request::Compile::RequestCompileRow {
				Entry: vec![vec![R!(Event.Path |> Lossy)]],

				..Options.clone()
			};

			match Builder.Fn(Options).await {
				// The source did not compile: the user is waiting for this
				// answer, so it is reported and the loop keeps listening.
				Err(Failure::RunFailure::Diagnostic(All)) => {
					for Each in All {
						tracing::error!("Watch: {}", Each);
					}
				},

				// The build itself cannot run. Every later write would fail
				// the same way, so it is reported once and the loop ends
				// instead of repeating it.
				Err(Failure::RunFailure::Pipeline(Cause)) => {
					tracing::error!(
						"Watch: rebuild could not run, stopping the \
						 watcher: {Cause}"
					);

					return Err(Cause);
				},

				Ok(()) => {},
			}
		}
	}

	Timer.Dispose();

	Ok(())
}

use crate::{Compiler::Lifecycle::Run::Failure, Configuration};
use super::{Adapter, Rebuild};
