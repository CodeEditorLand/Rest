//! # Compiler::Watch::Actual: the real rebuild
//!
//! ## What this is
//!
//! The `Rebuild` implementation the watcher really runs: the same build
//! `compile` runs, through the same pipeline and the same typed options.
//!
//! ## What it refuses
//!
//! - A swallowed compile error: the per-file diagnostics come back in the
//!   failure, so the loop is the one place that decides how they are reported.

use crate::{
	Compiler::{Run, Run::Failure::Enum as Failure},
	Configuration,
};
use super::Rebuild;

/// The rebuild the watcher really runs: the same build `compile` runs.
pub struct Struct;

impl Rebuild::Trait for Struct {
	async fn Fn(
		&self,

		Options:Configuration::Compile::Struct,
	) -> Result<(), Failure> {
		// The per-file diagnostics come back in the failure, so the loop is
		// the one place that decides how they are reported.
		Run::Attempt(Options, false, |_| {}).await
	}
}
