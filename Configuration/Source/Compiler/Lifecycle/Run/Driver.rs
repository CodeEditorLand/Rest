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
//! - Records one `Rest.Compiler` `Hosted::Stage` row per worker batch with
//!   wall, CPU and peak working set for the Compiler workload; telemetry is
//!   best-effort observation and never changes the returned count or failures.
//!
//! ## Limits
//!
//! - A panicked worker task is reported as a `Read` diagnostic named
//!   `<worker>`.
//! - The stage row is `Uncached`/`Always_Run`; per-file outcomes stay in the
//!   returned diagnostics, not in the record.

/// Compile every file, reporting each failure through `Report` in file order;
/// returns the success count and the failed diagnostics.
pub async fn Fn<Report:FnMut(Diagnostic::RunDiagnostic) + Send>(
	Compiler:&Arc<Compiler::RestCompiler>,

	Files:Vec<(String, String)>,

	Output:&str,

	Workers:usize,

	Report:&mut Report,
) -> (usize, Vec<Diagnostic::RunDiagnostic>) {

	let ((Count, Failed), Measured) = Hosted::Stage::Measure_Async(async {
		let mut Count = 0usize;

		let mut Failed:Vec<Diagnostic::RunDiagnostic> = Vec::new();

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
				let mut Results:Vec<(usize, Result<(), Diagnostic::RunDiagnostic>)> =
					futures::stream::iter(Files.into_iter().enumerate())
						.map(|(Index, (File, Root))| {
							let Compiler = Arc::clone(Compiler);

							let Output = Output.to_string();

							async move {
								(
									Index,

									{
										let Task = Hosted::Execution::Spawn::Blocking(
											Hosted::Execution::Lane::ExecutionLane::Background,

											move || {
												One::Fn(
													&Compiler, &File, &Root, &Output,
												)
											},
										)
										.await;

										Task.await.unwrap_or_else(|Cause| {
											Err(Diagnostic::RunDiagnostic {
												Cause:Cause.to_string(),

												File:"<worker>".to_string(),

												Read:true,
											})
										})
									},
								)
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
	})
	.await;

	let Detail = Hosted::Stage::Detail::New(
		Hosted::Stage::Cache_Status::Uncached,

		Hosted::Stage::Why_Rebuilt::Always_Run,
	)
	.With_Changed(Count > 0)
	.With_Success(Failed.is_empty());

	let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
		"Rest.Compiler",

		"Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Driver.rs",

		Measured,

		Detail,
	));

	(Count, Failed)
}

use std::sync::Arc;

use futures::StreamExt;

use crate::{
	Compiler,
	Compiler::Lifecycle::Run::{Diagnostic, One},
};
