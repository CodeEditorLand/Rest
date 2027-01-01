//! # Compiler::Lifecycle::Run::Fn: run one build and convert its failure
//!
//! ## Contract
//!
//! - `Fn(<Options>, <Parallel>) -> anyhow::Result<()>`: calls `Attempt` with a
//!   stderr reporter and converts its failure to an `anyhow` error.
//! - Refuses a failed file as success: any diagnostic makes `Attempt` return
//!   `Failure::RunFailure::Diagnostic` and `Fn` return `Err` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - A diagnostic failure is reported once more as a count; the per-file lines
//!   come from the reporter.

/// Compile every matching file below the entry root.
///
/// # Errors
///
/// Returns an error when `Attempt` returns a diagnostic or pipeline failure.
pub async fn Fn(
	Options: Configuration::Request::Compile::RequestCompileRow,

	Parallel: bool,
) -> anyhow::Result<()> {
	match Attempt::Fn(Options, Parallel, |Each| eprintln!("{}", Each)).await {
		Ok(()) => Ok(()),

		// A file that did not compile has already been reported and counted.
		// The run is still a failure: a build that emits nothing for a source
		// file must not exit zero, or the caller publishes a target that does
		// not contain what it claims.
		Err(Failure::RunFailure::Diagnostic(All)) => {
			Err(anyhow::anyhow!("{} file(s) failed to build", All.len()))
		},

		Err(Failure::RunFailure::Pipeline(Cause)) => Err(Cause),
	}
}

use crate::Configuration;
use super::{Attempt, Failure};
