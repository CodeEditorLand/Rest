//! # Compiler::Lifecycle::Run::Failure::ImplDisplay: render why a build did not succeed
//!
//! ## Contract
//!
//! - `Display` prints `{n} file(s) failed to build` or the pipeline cause.
//!
//! ## Limits
//!
//! - It carries no summary count beyond the diagnostic list length.

impl std::fmt::Display for RunFailure {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			RunFailure::Diagnostic(All) => {
				write!(Formatter, "{} file(s) failed to build", All.len())
			},

			RunFailure::Pipeline(Cause) => {
				write!(Formatter, "{}", Cause)
			},
		}
	}
}

use super::RunFailure;
