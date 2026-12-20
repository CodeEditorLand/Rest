//! # Compiler::Watch::Actual: the real rebuild
//!
//! ## Contract
//!
//! - `Struct`: the `Rebuild::Trait` implementation the watcher really runs.
//! - `Rebuild::Trait::Fn(&self, <Options>) -> Result<(), Failure::Enum>`: calls
//!   `Run::Attempt` with `Parallel: false` and a no-op reporter.
//! - Refuses a swallowed compile error: per-file diagnostics come back in
//!   `Failure::Enum::Diagnostic` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - It runs sequentially (`Parallel: false`); the loop decides how diagnostics
//!   are reported.

use crate::{
	Compiler::{Run, Run::Failure},
	Configuration,
};

use super::Rebuild;

/// The rebuild the watcher really runs: the same build `compile` runs,
/// sequentially.
pub struct Struct;

impl Rebuild::Trait for Struct {

	async fn Fn(
		&self,

		Options:Configuration::Compile::Struct,
	) -> Result<(), Failure::Enum> {
		// The per-file diagnostics come back in the failure, so the loop is
		// the one place that decides how they are reported.
		Run::Attempt(Options, false, |_| {}).await
	}
}
