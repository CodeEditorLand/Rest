//! # Compiler::Metric: the totals one build reports
//!
//! ## Contract
//!
//! - `Struct { Count, Elapsed, Waiting, Error }`: the running totals one build
//!   reports; `Count`, `Elapsed` and `Waiting` are updated by
//!   `Compiler::RestCompiler::Compile` for each successful compile, and `Error`
//!   for each failed one.
//! - `MUST` keep `Waiting` separate from `Elapsed`: `Elapsed` is compile work
//!   and `Waiting` is time waiting for the shared counter.
//!
//! ## Limits
//!
//! - No rate is computed; fields are raw totals.
//! - A failed compile counts in `Error` only; `Count`, `Elapsed` and `Waiting`
//!   describe successful compiles.

/// The running totals one build reports.
#[derive(Debug, Default)]
pub struct CompilerMetric {
	/// Files compiled.
	pub Count: usize,

	/// Time spent compiling.
	pub Elapsed: Duration,

	/// Time spent waiting to record it, on the shared counter.
	pub Waiting: Duration,

	/// Files that failed; incremented once per failed compile.
	pub Error: usize,
}

use std::time::Duration;
