//! # Compiler::Lifecycle::Run::Summary: the totals a build prints, and its telemetry
//!
//! ## Contract
//!
//! - `RunSummaryRow`: the counts, phase durations, wall duration, parallel flag
//!   and `Console`-only telemetry fields one build reports.
//! - `Fn(Each: &Struct)`: prints total processed, successful, failed, elapsed,
//!   walk, compile, per-file sum, lock wait and wall times; under `Console` it
//!   also emits the `rest.compile` span and log entry.
//! - `MUST` keep the per-file sum raw: under `Parallel` it can exceed the wall
//!   clock (mechanism: printed directly from `Totals.Elapsed`).
//! - Refuses a success log for a failed run: the log level is `info` only when
//!   `Failed == 0`, otherwise `error` (mechanism: `match FailedCount`).
//!
//! ## Limits
//!
//! - The telemetry span and log entry exist only under the `Console` feature.

#[path = "Summary/Fn.rs"]
pub mod Fn;

/// The numbers one build reports.
pub struct RunSummaryRow {
	/// Files compiled without a diagnostic.
	pub Count: usize,

	/// Files that failed.
	pub Failed: usize,

	/// The compiler's own totals.
	pub Totals: Metric::CompilerMetric,

	/// Time spent walking the roots.
	pub Walked: std::time::Duration,

	/// Time spent compiling.
	pub Compiled: std::time::Duration,

	/// Total wall duration of the run on the compiler clock.
	pub Wall: std::time::Duration,

	/// Whether the run used the concurrent driver.
	pub Parallel: bool,

	/// Files the walk found.
	#[cfg(feature = "Console")]
	pub FileCount: usize,

	/// Telemetry timestamp taken when the run started.
	#[cfg(feature = "Console")]
	pub Telemetry_Start: u64,
}

use crate::Compiler::Metric;
