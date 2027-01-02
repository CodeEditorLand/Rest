//! # Compiler::Lifecycle::Run::Attempt: one build over a selected root
//!
//! ## Contract
//!
//! - `Attempt(<Options>, <Parallel>, <Report>) -> Result<(),
//!   Failure::RunFailure>`: walks the roots (`Walk`), compiles every file
//!   (`Driver`), prints the summary (`Summary`) and returns the verdict.
//! - `With_Clock(<Options>, <Parallel>, <Clock>, <Report>)`: the same run over
//!   an injected `Hosted::Time::Clock::Clock` (tests pass a `Manual_Clock`).
//! - Refuses a build with no root: returns `Failure::RunFailure::Pipeline`
//!   (mechanism: `Result`).
//! - Refuses a failed file as success: any diagnostic makes `Attempt` return
//!   `Failure::RunFailure::Diagnostic` (mechanism: `Result`).
//! - `MUST` report concurrent work in file order (mechanism: `Driver` sorts by
//!   index).
//! - `MUST` initialize the process-wide Rayon pool once from
//!   `Hosted::Execution::Topology::Topology::Maintain().Rayon` before walking
//!   the roots so in-process callers outside `Rest::CLI::Run` share the
//!   memory-aware worker count and 64 MiB stacks (mechanism:
//!   `Hosted::Execution::Rayon::Ensure_Global`).
//!
//! ## Limits
//!
//! - A declaration file (`.d.ts`) is skipped by `Walk`.
//! - `Parallel` sizes workers with the memory-aware Hosted compiler worker
//!   budget bounded by CPU parallelism; `Parallel` false runs one worker and a
//!   single-core host resolves one worker.

/// Compile every matching file below the entry root, handing each failed file
/// to `Report` as it happens.
///
/// # Errors
///
/// Returns `Failure::RunFailure::Pipeline` when no compilation root was
/// selected, and `Failure::RunFailure::Diagnostic` with every failed file when
/// any file failed.
///
/// # Panics
///
/// Panics when the compiler's metric mutex is poisoned.
pub async fn Fn<Report: FnMut(Diagnostic::RunDiagnostic) + Send>(
	Options: Configuration::Request::Compile::RequestCompileRow,

	Parallel: bool,

	Report: Report,
) -> Result<(), Failure::RunFailure> {
	With_Clock(
		Options,
		Parallel,
		Arc::new(Hosted::Time::System_Clock::System_Clock::New()),
		Report,
	)
	.await
}

/// Compile every matching file below the entry root over an injected clock.
///
/// # Errors
///
/// Returns `Failure::RunFailure::Pipeline` when no compilation root was
/// selected, and `Failure::RunFailure::Diagnostic` with every failed file when
/// any file failed.
///
/// # Panics
///
/// Panics when the compiler's metric mutex is poisoned.
pub async fn With_Clock<Report: FnMut(Diagnostic::RunDiagnostic) + Send>(
	Options: Configuration::Request::Compile::RequestCompileRow,

	Parallel: bool,

	Clock: Arc<dyn Hosted::Time::Clock::Clock>,

	mut Report: Report,
) -> Result<(), Failure::RunFailure> {
	let _ = tracing_subscriber::fmt::try_init();

	#[cfg(feature = "Console")]
	let Telemetry_Start = Console::Telemetry::Emit::Timestamp::Fn();

	// The wall clock for the whole call. A single `Time elapsed` varied 7x
	// between runs of identical input, and the per-file sum cannot explain
	// it, so each phase reports its own span and the remainder is visible
	// as the difference rather than guessed at.
	let Started = Clock.Uptime();

	let Roots: Vec<String> = Options.Entry.iter().flatten().cloned().collect();

	if Roots.is_empty() {
		return Err(Failure::RunFailure::Pipeline(anyhow::anyhow!(
			"No compilation root was selected."
		)));
	}

	let Compiler = Arc::new(Compiler::RestCompiler::With_Clock(
		Options.Config.clone(),
		Arc::clone(&Clock),
	));

	let Output = Options.Output.clone();

	let Pattern = Options.Pattern.clone();

	println!("Compiling {} to {}", Roots.join(", "), Output);

	let WalkStarted = Clock.Uptime();

	// The root walk runs on the shared Hosted Rayon pool; initialize it once
	// from the memory-aware Maintain topology so in-process callers outside
	// Rest::CLI::Run (for example Maintain Compile) share the bounded worker
	// count and 64 MiB stacks instead of Rayon's default global pool.
	Hosted::Execution::Rayon::Ensure_Global(
		Hosted::Execution::Topology::Topology::Maintain().Rayon,
	);

	let Files = Walk::Fn(&Roots, &Options.Exclude, &Pattern);

	let Walked = Clock.Uptime().saturating_sub(WalkStarted);

	#[cfg(feature = "Console")]
	let FileCount = Files.len();

	println!("Found {} files in {}", Files.len(), Roots.join(", "));

	let Workers = match Parallel {
		true => {
			Hosted::Execution::Worker::Resolve(
				Hosted::Execution::Worker::Workload::Compiler,
				Hosted::Execution::Worker::Resources::Read(),
				None,
			)
		},

		false => 1,
	};

	let CompileStarted = Clock.Uptime();

	let (Count, Failed) =
		Driver::Fn(&Compiler, Files, &Output, Workers, &mut Report).await;

	let Finished = Clock.Uptime();

	Summary::Fn::Fn(&Summary::RunSummaryRow {
		Compiled: Finished.saturating_sub(CompileStarted),

		Count,

		Failed: Failed.len(),

		Parallel,

		#[cfg(feature = "Console")]
		FileCount,

		Wall: Finished.saturating_sub(Started),

		#[cfg(feature = "Console")]
		Telemetry_Start,

		Totals: {
			let Eliminated: Metric::CompilerMetric = {
				let Outlook = Compiler
					.Metric
					.lock()
					.unwrap_or_else(Hosted::Poison::Recover::Fn);

				Metric::CompilerMetric {
					Count: Outlook.Count,

					Elapsed: Outlook.Elapsed,

					Error: Outlook.Error,

					Waiting: Outlook.Waiting,
				}
			};

			Eliminated
		},

		Walked,
	});

	match Failed.is_empty() {
		true => Ok(()),

		false => Err(Failure::RunFailure::Diagnostic(Failed)),
	}
}

use std::sync::Arc;

use Hosted::Time::Clock::Clock as _;

use crate::{
	Compiler::{self, Metric},
	Configuration,
};
use super::{Diagnostic, Driver, Failure, Summary, Walk};
