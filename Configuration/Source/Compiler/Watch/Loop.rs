//! # Compiler::Watch::Loop: the rebuild loop
//!
//! ## Contract
//!
//! - `Fn(Build, Receive, Stop, Options, Builder) -> anyhow::Result<()>`:
//!   selects on the stop signal and the watcher channel and rebuilds once per
//!   `Modify(Data)` event whose path ends in `.ts`, until `Stop` fires or the
//!   channel closes.
//! - `MUST` keep listening after a compile error: `Failure::Enum::Diagnostic`
//!   is logged per diagnostic and the loop continues (mechanism: `match`).
//! - `MUST` end on a closed channel: `Receive.recv()` returning `None` breaks
//!   the loop rather than parking on a queue nobody reads (mechanism: `match`).
//! - Refuses a build that cannot run: `Failure::Enum::Pipeline` is logged once
//!   and returned as `Err` (mechanism: `match`/`Result`).
//!
//! ## Limits
//!
//! - Only `notify::EventKind::Modify(ModifyKind::Data(_))` on a `.ts` path
//!   triggers a rebuild; other event kinds and extensions are ignored.
//! - A watcher error (`Err` from the channel) is logged and does not end the
//!   loop.

use std::sync::Arc;

use tokio::sync::{Notify, mpsc};

use crate::{Compiler::Run::Failure, Configuration};
use super::Rebuild;

/// The watch loop: one rebuild per write, until the consumer is gone or the
/// build itself cannot run.
///
/// # Errors
///
/// Returns the pipeline cause when a rebuild fails with
/// `Failure::Enum::Pipeline`; compile diagnostics are logged and do not end
/// the loop.
pub(crate) async fn Fn<Build:Rebuild::Trait>(
	mut Receive:mpsc::UnboundedReceiver<notify::Result<notify::Event>>,

	Stop:Arc<Notify>,

	Options:Configuration::Compile::Struct,

	Builder:&Build,
) -> anyhow::Result<()> {
	loop {
		let Maybe = tokio::select! {
			// The consumer asked the loop to end.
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
											Entry:vec![vec![R!(Path |> Lossy)]],
											..Options.clone()
										};

											match Builder.Fn(Options).await {
												// The source did not compile:
												// the user is waiting for this
												// answer, so it is reported and
												// the loop keeps listening.
												Err(
													Failure::Enum::Diagnostic(
														All,
													),
												) => {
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
												Err(
													Failure::Enum::Pipeline(
														Cause,
													),
												) => {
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
			},

			None => {
				break;
			},
		}
	}

	Ok(())
}
