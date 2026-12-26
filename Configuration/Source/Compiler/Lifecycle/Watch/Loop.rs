//! # Compiler::Lifecycle::Watch::Loop: the rebuild loop
//!
//! ## Contract
//!
//! - `Fn(Build, Receive, Pending, Stop, Options, Builder) ->
//!   anyhow::Result<()>`: selects on the stop signal, the bounded watcher
//!   channel and the coalescing overflow slot, and rebuilds once per
//!   `Modify(Data)` event whose path ends in `.ts`, until `Stop` fires or the
//!   channel closes.
//! - `MUST` keep listening after a compile error: `Failure::Enum::Diagnostic`
//!   is logged per diagnostic and the loop continues (mechanism: `match`).
//! - `MUST` end on a closed channel: `Receive.recv()` returning `None` drains a
//!   coalesced overflow and then breaks the loop rather than parking on a queue
//!   nobody reads (mechanism: `match`).
//! - `MUST` drain the bounded queue before the overflow slot so a saturated
//!   queue cannot starve the events already queued (mechanism: `biased` select
//!   order).
//! - Refuses a build that cannot run: `Failure::Enum::Pipeline` is logged once
//!   and returned as `Err` (mechanism: `match`/`Result`).
//!
//! ## Limits
//!
//! - Only `notify::EventKind::Modify(ModifyKind::Data(_))` on a TypeScript path
//!   (`.ts`, `.tsx`, `.mts`, `.cts`) triggers a rebuild; other event kinds and
//!   extensions are ignored.
//! - A watcher error (`Err` from the channel) is logged and does not end the
//!   loop.
//! - A coalesced overflow event carries the merged paths of the triggers that
//!   arrived while the queue was full; rebuild order between those paths is the
//!   merge order, not the write order.

/// The watch loop: one rebuild per write, until the consumer is gone or the
/// build itself cannot run.
///
/// # Errors
///
/// Returns the pipeline cause when a rebuild fails with
/// `Failure::Enum::Pipeline`; compile diagnostics are logged and do not end
/// the loop.
pub(crate) async fn Fn<Build:Rebuild::Trait>(
	mut Receive:mpsc::Receiver<notify::Result<notify::Event>>,

	Pending:Arc<Delivery::Pending::Struct>,

	Stop:Arc<Notify>,

	Options:Configuration::Request::Compile::Struct,

	Builder:&Build,
) -> anyhow::Result<()> {

	loop {
		let Maybe = tokio::select! {
			biased;

			// The consumer asked the loop to end.
			_ = Stop.notified() => break,

			// The bounded queue first: a full queue means the coalesced
			// overflow waits until the queue has drained.
			Maybe = Receive.recv() => Maybe,

			// The queue is empty and the sender coalesced a trigger into
			// `Pending` while it was full.
			_ = Pending.Wait() => match Pending.Take() {
				Some(Result) => Some(Result),

				None => continue,
			},
		};

		let Result = match Maybe {
			Some(Result) => Result,

			// Channel closed: still deliver a coalesced overflow, if any,
			// before ending.
			None => {
				match Pending.Take() {
					Some(Result) => Result,

					None => break,
				}
			},
		};

		match Result {
			Ok(Event) => {
				match Event.kind {
					notify::EventKind::Modify(
						notify::event::ModifyKind::Data(_),
					) => {
						for Path in Event.paths {
							match Path
								.extension()
								.and_then(|Each| Each.to_str())
								.is_some_and(|Each| {
									matches!(Each, "ts" | "tsx" | "mts" | "cts")
								}) {
								true => {
									let Options =
										Configuration::Request::Compile::Struct {
											Entry:vec![vec![R!(Path |> Lossy)]],
											..Options.clone()
										};

									match Builder.Fn(Options).await {
										// The source did not compile:
										// the user is waiting for this
										// answer, so it is reported and
										// the loop keeps listening.
										Err(Failure::Enum::Diagnostic(All)) => {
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
										Err(Failure::Enum::Pipeline(Cause)) => {
											tracing::error!(
												"Watch: rebuild could \
												 not run, stopping \
												 the watcher: {Cause}"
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
	}

	Ok(())
}

use std::sync::Arc;

use tokio::sync::{Notify, mpsc};

use crate::{Compiler::Lifecycle::Run::Failure, Configuration};

use super::{Delivery, Rebuild};
