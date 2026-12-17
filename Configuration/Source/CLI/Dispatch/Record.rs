//! # CLI::Dispatch::Record: one way a store table write is reported
//!
//! ## What this is
//!
//! The two shapes a store write's outcome is printed in: a plain count
//! (`<name>\t<n> record(s) written`) and a scoped count that also names the
//! pass's coverage (`<name>\t<n> record(s) written (s scanned, k skipped)`).
//!
//! ## Why it exists
//!
//! Every verb that writes fact tables repeated the same `match` twice per
//! table - one arm printing the count, one arm printing `not written: {why}`.
//! Fifteen copies of that match are fifteen chances for one table to report a
//! failure as a success; one owner keeps the format and the failure text in
//! one place.
//!
//! ## What it refuses
//!
//! - A swallowed write failure: the error arm prints `not written: {Why}`,
//!   never drops it.
//! - A second format: the table name, the count and the coverage are the only
//!   inputs.

/// Report a table write that carries no coverage figures.
pub fn Plain(Name:&str, Outcome:Result<usize, String>) {
	match Outcome {
		Ok(Count) => {
			println!("{Name}\t{Count} record(s) written")
		},

		Err(Why) => eprintln!("not written: {Why}"),
	}
}

/// Report a table write together with the pass's scanned/skipped coverage.
pub fn Scoped(
	Name:&str,

	Outcome:Result<usize, String>,

	Scanned:usize,

	Skipped:usize,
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
