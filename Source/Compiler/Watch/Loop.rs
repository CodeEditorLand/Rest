//! # Compiler::Watch::Loop: the rebuild loop
//!
//! ## What this is
//!
//! One rebuild per write, until the consumer is gone or the build itself cannot
//! run. It selects on the stop signal and the event channel, and rebuilds only
//! `Modify(Data)` events whose path ends in `.ts`.
//!
//! ## What it refuses
//!
//! - A wait on a channel that cannot deliver: a failed delivery means the
//!   consumer has left, so the stop signal ends the loop instead of parking it
//!   on a queue nobody will read.
//! - A dropped rebuild outcome: a diagnostic is reported and the loop keeps
//!   listening, while a build that cannot run is reported once and ends it.

use std::sync::Arc;

use tokio::sync::{Notify, mpsc};

use crate::{Compiler::Run::Failure, Configuration};
use super::Rebuild;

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
pub(crate) async fn Fn<Build:Rebuild::Trait>(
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
