//! # CLI::Run::Service::Record::Scoped: report a table write with coverage
//!
//! ## Contract
//!
//! - `Fn(&str, Result<usize, String>, usize, usize)`: prints `<name>\t<n>
//!   record(s) written (s scanned, k skipped)` on success, or `not written:
//!   {why}` to stderr on failure.
//! - `MUST NOT` swallow a write failure (mechanism: exhaustive `match` on
//!   `Result`).
//!
//! ## Limits
//!
//! - It prints only and does not return a result to the caller.

/// Report a table write together with the pass's scanned/skipped coverage.
pub fn Fn(
	Name: &str,

	Outcome: Result<usize, String>,

	Scanned: usize,

	Skipped: usize,
) {
	match Outcome {
		Ok(Count) => {
			println!(
				"{Name}\t{Count} record(s) written ({Scanned} scanned, \
				 {Skipped} skipped)"
			)
		},

		Err(Why) => eprintln!("not written: {Why}"),
	}
}
