//! # CLI::Path::Parallel::Machine: how many cores the machine reports
//!
//! ## Contract
//!
//! - `Fn() -> usize`: the machine's available parallelism, defaulting to 4 and
//!   at least 1.
//!
//! ## Limits
//!
//! - It reports the process-visible parallelism, not a physical core count.

/// How many cores the machine reports.
pub(super) fn Fn() -> usize {

	std::thread::available_parallelism()
		.map(|Each| Each.get())
		.unwrap_or(4)
		.max(1)
}
