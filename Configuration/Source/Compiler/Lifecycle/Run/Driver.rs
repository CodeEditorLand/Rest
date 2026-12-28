//! # Compiler::Lifecycle::Run::Driver: compile every file, sequentially or concurrently
//!
//! ## Contract
//!
//! - `Fn(<Compiler>, <Files>, <Output>, <Workers>, <Report>) -> <Outcome>`:
//!   compiles every file through `One::Fn`, returning the success count and the
//!   failed diagnostics and passing each failure to `Report`.
//! - `MUST` attempt every file even after a failure (mechanism: loop/stream
//!   continues).
//! - `MUST` report in file order: the concurrent path sorts by file index
//!   before calling `Report` (mechanism: `Results.sort_by_key`).
//! - `MUST` bound concurrency by `Workers` (mechanism: `buffer_unordered`).
//!
//! ## Limits
//!
//! - A panicked worker task is reported as a `Read` diagnostic named
//!   `<worker>`.

/// Compile every file, reporting each failure through `Report` in file order;
/// returns the success count and the failed diagnostics.
pub async fn Fn<Report:FnMut(Diagnostic::Struct) + Send>(
	Compiler:&Arc<Compiler::Struct>,

	Files:Vec<(String, String)>,

	Output:&str,

	Workers:usize,

	Report:&mut Report,
) -> (usize, Vec<Diagnostic::Struct>) {

	let mut Count = 0usize;

	let mut Failed:Vec<Diagnostic::Struct> = Vec::new();

	match Workers > 1 {
		false => {
			for (File, Root) in Files {
				match One::Fn(Compiler, &File, &Root, Output) {
					Ok(()) => {
						Count += 1;
					},

					Err(Each) => {
						Report(Each.clone());

						Failed.push(Each);
					},
				}
			}
		},

		true => {
			let mut Results:Vec<(usize, Result<(), Diagnostic::Struct>)> =
				futures::stream::iter(Files.into_iter().enumerate())
					.map(|(Index, (File, Root))| {
						let Compiler = Arc::clone(Compiler);

						let Output = Output.to_string();

						async move {
							(
								Index,

								tokio::task::spawn_blocking(move || {
									One::Fn(&Compiler, &File, &Root, &Output)
								})
								.await
								.unwrap_or_else(|Cause| {
									Err(Diagnostic::Struct {
										Cause:Cause.to_string(),

										File:"<worker>".to_string(),

										Read:true,
									})
								}),
							)
						}
					})
					.buffer_unordered(Workers)
					.collect()
					.await;

			// Concurrent work finishes in any order; the report does not.
			Results.sort_by_key(|(Index, _)| *Index);

			use futures::StreamExt;

			for (_, Outcome) in Results {
				match Outcome {
					Ok(()) => {
						Count += 1;
					},

					Err(Each) => {
						Report(Each.clone());

						Failed.push(Each);
					},
				}
			}
		},
	}

	(Count, Failed)
}

use std::sync::Arc;

use crate::{
	Compiler,
	Compiler::Lifecycle::Run::{Diagnostic, One},
};
