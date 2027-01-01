//! # Compiler::Lifecycle::Run::Failure: why a build did not succeed
//!
//! ## Contract
//!
//! - `Enum::Diagnostic(Vec<Diagnostic::RunDiagnostic>)`: files did not build; the run
//!   continued.
//! - `Enum::Pipeline(anyhow::Error)`: the build could not run at all.
//! - `Display` prints `{n} file(s) failed to build` or the pipeline cause.
//! - Refuses a collapsed distinction: the two cases are separate variants
//!   (mechanism: enum).
//!
//! ## Limits
//!
//! - It carries no summary count beyond the diagnostic list length.

#[path = "Failure/ImplDisplay.rs"]
pub mod ImplDisplay;

#[path = "Failure/ImplError.rs"]
pub mod ImplError;

/// Why a build did not succeed: per-file diagnostics or a pipeline failure.
#[derive(Debug)]
pub enum RunFailure {

	/// Files did not build, one diagnostic each; the run continued.
	Diagnostic(Vec<Diagnostic::RunDiagnostic>),

	/// The build could not run: for example, no root was selected.
	Pipeline(anyhow::Error),
}

use crate::Compiler::Lifecycle::Run::Diagnostic;
