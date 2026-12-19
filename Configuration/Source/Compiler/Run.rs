//! # Compiler::Run: one build over a selected root
//!
//! ## What this is
//!
//! The `compile` verb's work: the walk (`Walk`), the per-file compile
//! (`One`), the sequential or concurrent driver (`Driver`) and the summary
//! (`Summary`), in that order. This file owns the order and the verdict.
//!
//! ## Why it exists
//!
//! A one-shot build and a watched rebuild must produce the same output path
//! for the same input, so both call this function; and the phases are separate
//! modules so a caller can see each one's contract on its own.
//!
//! ## What it refuses
//!
//! - A declaration file: `.d.ts` files describe types and produce no
//!   JavaScript, so they are skipped (`Walk`).
//! - A failed file that stops the build: a read or compile error is reported
//!   and counted, and the remaining files still run (`Driver`).
//! - A second summary site: the totals come from the compiler's own `Metric`,
//!   so a file that failed is counted once (`Summary`).
//! - A failure that does not say what kind it is: every failure is either a
//!   `Diagnostic` about one file or the `Pipeline` being unable to run, so a
//!   caller can tell the answer a user is waiting for from its own malfunction.
//! - An ignored concurrency request: `Parallel` selects the driver, so a caller
//!   that asks for concurrency gets it or gets the sequential path by naming
//!   it.
//! - An order that depends on timing: concurrent work reports in file order, so
//!   two runs of the same tree print the same diagnostics in the same sequence.
//!
//! Implementation detail: the file list is collected before the loop so the
//! count can be printed before the work starts.

pub mod Diagnostic;

pub mod Driver;

pub mod Failure;

pub mod One;

pub mod Summary;

pub mod Walk;

use std::sync::Arc;

use crate::{
	Compiler::{self, Metric},
	Configuration,
};

/// Compile every matching file below the entry root, handing each failed file
/// to `Report` as it happens.
///
/// ## Why it exists
///
/// The caller decides where a diagnostic goes: the `compile` verb prints it,
/// the watcher reports it through its own channel. Splitting the walk from the
/// report means both see the same failure in the same order.
///
/// ## What it refuses
///
/// - A build with no root: nothing can be walked, so that is a `Pipeline`
///   failure rather than an empty success.
/// - A first failure that stops the rest: every file is attempted, and all
///   diagnostics come back together.
/// - Concurrency that outruns the machine: the worker count is the available
///   parallelism, capped, so a wide tree cannot open thousands of blocking
///   threads.
pub async fn Attempt<Report:FnMut(Diagnostic::Struct) + Send>(
	Options:Configuration::Compile::Struct,

	Parallel:bool,

	mut Report:Report,
) -> Result<(), Failure::Enum> {
	let _ = tracing_subscriber::fmt::try_init();

	#[cfg(feature = "Console")]
	let Telemetry_Start = Console::Telemetry::Timestamp();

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

	let Compiled = CompileStarted.elapsed();

	let Totals:Metric::Struct = {
		let Outlook = Compiler.Metric.lock().unwrap();

		Metric::Struct {
			Count:Outlook.Count,

			Elapsed:Outlook.Elapsed,

			Error:Outlook.Error,

			Waiting:Outlook.Waiting,
		}
	};

	Summary::Fn(&Summary::Struct {
		Compiled,

		Count,

		Failed:Failed.len(),

		#[cfg(feature = "Console")]
		FileCount,

		Parallel,

		Started,

		#[cfg(feature = "Console")]
		Telemetry_Start,

		Totals,

		Walked,
	});

	match Failed.is_empty() {
		true => Ok(()),

		false => Err(Failure::Enum::Diagnostic(Failed)),
	}
}

/// Compile every matching file below the entry root.
///
/// ## What it refuses
///
/// A build that reports failed files as a success: the exit code of a build
/// verb is the answer to "did this tree compile", and a caller that cannot
/// trust it will publish artifacts that were never produced.
pub async fn Fn(
	Options:Configuration::Compile::Struct,

	Parallel:bool,
) -> anyhow::Result<()> {
	match Attempt(Options, Parallel, |Each| eprintln!("{}", Each)).await {
		Ok(()) => Ok(()),

		// A file that did not compile has already been reported and counted.
		// The run is still a failure: a build that emits nothing for a source
		// file must not exit zero, or the caller publishes a target that does
		// not contain what it claims.
		Err(Failure::Enum::Diagnostic(All)) => {
			Err(anyhow::anyhow!("{} file(s) failed to build", All.len()))
		},

		Err(Failure::Enum::Pipeline(Cause)) => Err(Cause),
	}
}
