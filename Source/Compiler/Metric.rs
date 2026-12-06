//! # Compiler::Metric: the totals one build reports
//!
//! ## What this is
//!
//! The three numbers a build keeps while it runs: how many files it
//! compiled, how long that took, and how many failed.
//!
//! ## Why it exists
//!
//! `Compiler::Struct::Compile` is called per file and cannot print a
//! summary; the runner that owns the compiler prints one at the end. One
//! shared value means the per-file work and the final report read the same
//! counters.
//!
//! ## What it refuses
//!
//! - A global: the totals belong to one compiler, so two builds in one process
//!   cannot mix their numbers.
//! - A computed rate: the fields are the raw totals; a rate is a rendering
//!   decision for the reporter.

use std::time::Duration;

/// The running totals one build reports.
#[derive(Debug, Default)]
pub struct Struct {
	/// Files compiled.
	pub Count:usize,

	/// Time spent compiling.
	pub Elapsed:Duration,

	/// Files that failed.
	pub Error:usize,
}
