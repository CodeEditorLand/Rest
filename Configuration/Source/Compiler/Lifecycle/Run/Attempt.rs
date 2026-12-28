//! # Compiler::Lifecycle::Run::Attempt: one build over a selected root
//!
//! ## Contract
//!
//! - `Attempt(<Options>, <Parallel>, <Report>) -> Result<(), Failure::Enum>`:
//!   walks the roots (`Walk`), compiles every file (`Driver`), prints the
//!   summary (`Summary`) and returns the verdict.
//! - Refuses a build with no root: returns `Failure::Enum::Pipeline`
//!   (mechanism: `Result`).
//! - Refuses a failed file as success: any diagnostic makes `Attempt` return
//!   `Failure::Enum::Diagnostic` (mechanism: `Result`).
//! - `MUST` report concurrent work in file order (mechanism: `Driver` sorts by
//!   index).
//!
//! ## Limits
//!
//! - A declaration file (`.d.ts`) is skipped by `Walk`.
//! - `Parallel` caps workers at the machine parallelism or 16, whichever is
//!   smaller; a single-core machine takes the sequential path.

/// Compile every matching file below the entry root, handing each failed file
/// to `Report` as it happens.
///
/// # Errors
///
/// Returns `Failure::Enum::Pipeline` when no compilation root was selected, and
/// `Failure::Enum::Diagnostic` with every failed file when any file failed.
///
/// # Panics
///
/// Panics when the compiler's metric mutex is poisoned.
pub async fn Fn<Report:FnMut(Diagnostic::Struct) + Send>(
	Options:Configuration::Request::Compile::Struct,

	Parallel:bool,

	mut Report:Report,
) -> Result<(), Failure::Enum> {

	let _ = tracing_subscriber::fmt::try_init();

	#[cfg(feature = "Console")]
	let Telemetry_Start = Console::Telemetry::Emit::Timestamp::Fn();

	// The wall clock for the whole call. A single `Time elapsed` varied 7x
	// between runs of identical input, and the per-file sum cannot explain
	// it, so each phase reports its own span and the remainder is visible
	// as the difference rather than guessed at.
	let Started = std::time::Instant::now();

	let Roots:Vec<String> = Options.Entry.iter().flatten().cloned().collect();

	if Roots.is_empty() {
		return Err(Failure::Enum::Pipeline(anyhow::anyhow!(
			"No compilation root was selected."
		)));
	}

	let Compiler = Arc::new(Compiler::Struct::Fn(Options.Config.clone()));

	let Output = Options.Output.clone();

	let Pattern = Options.Pattern.clone();

	println!("Compiling {} to {}", Roots.join(", "), Output);

	let WalkStarted = std::time::Instant::now();

	let Files = Walk::Fn(&Roots, &Options.Exclude, &Pattern);

	let Walked = WalkStarted.elapsed();

	#[cfg(feature = "Console")]
	let FileCount = Files.len();

	println!("Found {} files in {}", Files.len(), Roots.join(", "));

	let Workers = match Parallel {
		true => {
			std::thread::available_parallelism()
				.map(|Each| Each.get())
				.unwrap_or(4)
				.min(16)
		},

		false => 1,
	};

	let CompileStarted = std::time::Instant::now();

	let (Count, Failed) =
		Driver::Fn(&Compiler, Files, &Output, Workers, &mut Report).await;

	Summary::Fn::Fn(&Summary::Struct {
		Compiled:CompileStarted.elapsed(),

		Count,

		Failed:Failed.len(),

		Parallel,

		#[cfg(feature = "Console")]
		FileCount,

		Started,

		#[cfg(feature = "Console")]
		Telemetry_Start,

		Totals:{
			let Eliminated:Metric::Struct = {
				let Outlook = Compiler
					.Metric
					.lock()
					.unwrap_or_else(Hosted::Poison::Recover::Fn);

				Metric::Struct {
					Count:Outlook.Count,

					Elapsed:Outlook.Elapsed,

					Error:Outlook.Error,

					Waiting:Outlook.Waiting,
				}
			};

			Eliminated
		},

		Walked,
	});

	match Failed.is_empty() {
		true => Ok(()),

		false => Err(Failure::Enum::Diagnostic(Failed)),
	}
}

use std::sync::Arc;

use crate::{
	Compiler::{self, Metric},
	Configuration,
};

use super::{Diagnostic, Driver, Failure, Summary, Walk};
