//! # Compiler::Run::Driver: compile every file, sequentially or concurrently
//!
//! ## What this is
//!
//! The loop over the walked file list: the sequential path compiles in file
//! order; the concurrent path compiles on a bounded worker pool and reports in
//! file order. Each failure is handed to the caller's `Report` as it is known.
//!
//! ## Why it exists
//!
//! The caller decides where a diagnostic goes: the `compile` verb prints it,
//! the watcher reports it through its own channel. Splitting the driver from
//! the report means both see the same failure in the same order.
//!
//! ## What it refuses
//!
//! - A first failure that stops the rest: every file is attempted, and all
//!   diagnostics come back together.
//! - Concurrency that outruns the machine: the worker count is capped by the
//!   caller, so a wide tree cannot open thousands of blocking threads.
//! - An order that depends on timing: concurrent work reports in file order, so
//!   two runs of the same tree print the same diagnostics in the same sequence.

use std::sync::Arc;

use crate::{
	Compiler,
	Compiler::Run::{Diagnostic, One},
};

/// Compile every file, reporting each failure through `Report` in file order.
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
			use futures::StreamExt;

			let mut Results:Vec<(usize, Result<(), Diagnostic::Struct>)> =
				futures::stream::iter(Files.into_iter().enumerate())
					.map(|(Index, (File, Root))| {
						let Compiler = Arc::clone(Compiler);

						let Output = Output.to_string();

						async move {
							let Outcome =
								tokio::task::spawn_blocking(move || {
									One::Fn(&Compiler, &File, &Root, &Output)
								})
								.await
								.unwrap_or_else(|Cause| {
									Err(Diagnostic::Struct {
										File:"<worker>".to_string(),

										Cause:Cause.to_string(),

										Read:true,
									})
								});

							(Index, Outcome)
						}
					})
					.buffer_unordered(Workers)
					.collect()
					.await;

			// Concurrent work finishes in any order; the report does not.
			Results.sort_by_key(|(Index, _)| *Index);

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
