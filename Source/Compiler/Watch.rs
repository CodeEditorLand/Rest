//! # Compiler::Watch: rebuild one file whenever it is written
//!
//! ## What this is
//!
//! The watch loop: a recursive watcher over the selected root, and one
//! rebuild of the changed `.ts` file through `Compiler::Run::Fn`.
//!
//! ## Why it exists
//!
//! A rebuild must use the same root, pattern, options and output mapping as
//! the build it follows, so the change it produces is the change a full run
//! would produce. Calling `Run::Fn` with the same options is the only way
//! to guarantee that.
//!
//! ## What it refuses
//!
//! - A changed file of another kind: only a `.ts` path triggers a rebuild.
//! - A rebuild that stops the loop: a compile error is reported and the watcher
//!   keeps listening.
//! - A second watcher: one recursive watch over the selected root.

use std::path::PathBuf;

use crate::{Compiler::Run, Configuration};

/// Recompile a single changed file whenever it is written.
pub async fn Fn(
	Root:PathBuf,

	Options:Configuration::Compile::Struct,
) -> anyhow::Result<()> {
	let (Send, mut Receive) = tokio::sync::mpsc::unbounded_channel();

	let mut Watcher = notify::RecommendedWatcher::new(
		move |Result| {
			let _ = Send.send(Result);
		},
		notify::Config::default(),
	)?;

	use notify::Watcher as _;

	Watcher.watch(Root.as_ref(), notify::RecursiveMode::Recursive)?;

	loop {
		match Receive.recv().await {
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

											let _ =
												Run::Fn(Options, false).await;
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
