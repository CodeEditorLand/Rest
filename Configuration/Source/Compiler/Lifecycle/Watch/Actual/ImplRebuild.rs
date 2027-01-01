//! # Compiler::Lifecycle::Watch::Actual::ImplRebuild: the real rebuild implementation
//!
//! ## Contract
//!
//! - `Rebuild::WatchRebuild::Fn(&self, <Options>) -> Result<(),
//!   Failure::RunFailure>`: calls `Run::Attempt` with `Parallel: false` and a
//!   no-op reporter.
//! - Refuses a swallowed compile error: per-file diagnostics come back in
//!   `Failure::RunFailure::Diagnostic` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - It runs sequentially (`Parallel: false`); the loop decides how diagnostics
//!   are reported.

impl Rebuild::WatchRebuild for WatchActual {
	async fn Fn(
		&self,

		Options: Configuration::Request::Compile::RequestCompileRow,
	) -> Result<(), Failure::RunFailure> {
		// The per-file diagnostics come back in the failure, so the loop is
		// the one place that decides how they are reported.
		Run::Attempt::Fn(Options, false, |_| {}).await
	}
}

use crate::{
	Compiler::Lifecycle::Run::{self, Failure},
	Configuration,
};
use super::{super::Rebuild, WatchActual};
