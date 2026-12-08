//! # Compiler::Run::Failure: why a build did not succeed
//!
//! ## What this is
//!
//! Either files that did not build - one diagnostic each, the run continuing -
//! or a build that could not run at all.
//!
//! ## What it refuses
//!
//! - A collapsed distinction: the two cases are separate variants, so a caller
//!   cannot discard the difference by ignoring an `anyhow::Error`.

use crate::Compiler::Run::Diagnostic::Struct as Diagnostic;

/// Why a build produced no output for at least one file.
///
/// ## Why it exists
///
/// A watch loop must tell two failures apart. A file that does not compile is
/// the answer the user is waiting for, so the loop reports it and keeps
/// listening. A build that cannot run at all is the loop's own malfunction, and
/// repeating it on every write helps nobody. One type carries both so a caller
/// cannot discard the distinction by ignoring an `anyhow::Error`.
#[derive(Debug)]
pub enum Enum {
	/// Files did not build, one diagnostic each; the run continued.
	Diagnostic(Vec<Diagnostic>),

	/// The build could not run: there was no root, so nothing was attempted.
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
