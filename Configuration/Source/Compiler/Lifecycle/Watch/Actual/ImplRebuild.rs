//! # Compiler::Lifecycle::Watch::Actual::ImplRebuild: the real rebuild implementation
//!
//! ## Contract
//!
//! - `Rebuild::Trait::Fn(&self, <Options>) -> Result<(), Failure::Enum>`: calls
//!   `Run::Attempt` with `Parallel: false` and a no-op reporter.
//! - Refuses a swallowed compile error: per-file diagnostics come back in
//!   `Failure::Enum::Diagnostic` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - It runs sequentially (`Parallel: false`); the loop decides how diagnostics
//!   are reported.

impl Rebuild::Trait for Struct {
	async fn Fn(
		&self,

		Options:Configuration::Request::Compile::Struct,
	) -> Result<(), Failure::Enum> {
		// The per-file diagnostics come back in the failure, so the loop is
		// the one place that decides how they are reported.
		Run::Attempt::Fn(Options, false, |_| {}).await
	}
}

use crate::{
	Compiler::Lifecycle::Run::{self, Failure},
	Configuration,
};

use super::super::Rebuild;
use super::Struct;
