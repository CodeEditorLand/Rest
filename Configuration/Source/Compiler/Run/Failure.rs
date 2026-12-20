//! # Compiler::Run::Failure: why a build did not succeed
//!
//! ## Contract
//!
//! - `Enum::Diagnostic(Vec<Diagnostic::Struct>)`: files did not build; the run
//!   continued.
//! - `Enum::Pipeline(anyhow::Error)`: the build could not run at all.
//! - `Display` prints `{n} file(s) failed to build` or the pipeline cause.
//! - Refuses a collapsed distinction: the two cases are separate variants
//!   (mechanism: enum).
//!
//! ## Limits
//!
//! - It carries no summary count beyond the diagnostic list length.

use crate::Compiler::Run::Diagnostic;

/// Why a build did not succeed: per-file diagnostics or a pipeline failure.
#[derive(Debug)]
pub enum Enum {

	/// Files did not build, one diagnostic each; the run continued.
	Diagnostic(Vec<Diagnostic::Struct>),

	/// The build could not run: for example, no root was selected.
	Pipeline(anyhow::Error),
}

impl std::fmt::Display for Enum {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Enum::Diagnostic(All) => {
				write!(Formatter, "{} file(s) failed to build", All.len())
			},

			Enum::Pipeline(Cause) => {
				write!(Formatter, "{}", Cause)
			},
		}
	}
}

impl std::error::Error for Enum {}
