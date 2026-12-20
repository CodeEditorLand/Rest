//! # Compiler::Metric: the totals one build reports
//!
//! ## Contract
//!
//! - `Struct { Count, Elapsed, Waiting, Error }`: the running totals one build
//!   reports; `Count`, `Elapsed` and `Waiting` are updated by
//!   `Compiler::Struct::Compile`.
//! - `MUST` keep `Waiting` separate from `Elapsed`: `Elapsed` is compile work
//!   and `Waiting` is time waiting for the shared counter.
//!
//! ## Limits
//!
//! - `Error` is never incremented by the compiler.
//! - No rate is computed; fields are raw totals.

use std::time::Duration;

/// The running totals one build reports.
#[derive(Debug, Default)]
pub struct Struct {

	/// Files compiled.
	pub Count:usize,

	/// Time spent compiling.
	pub Elapsed:Duration,

	/// Time spent waiting to record it, on the shared counter.
	pub Waiting:Duration,

	/// Files that failed; never incremented by the compiler.
	pub Error:usize,
}
