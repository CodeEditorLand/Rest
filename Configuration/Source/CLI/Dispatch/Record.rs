//! # CLI::Dispatch::Record: one way a store table write is reported
//!
//! ## Contract
//!
//! - `Plain(&str, Result<usize, String>)`: prints `<name>\t<n> record(s)
//!   written` on success, or `not written: {why}` to stderr on failure.
//! - `Scoped(&str, Result<usize, String>, usize, usize)`: prints `<name>\t<n>
//!   record(s) written (s scanned, k skipped)` on success, or `not written:
//!   {why}` to stderr on failure.
//! - `MUST NOT` swallow a write failure: the error arm always prints the reason
//!   (mechanism: exhaustive `match` on `Result`).
//!
//! ## Limits
//!
//! - It prints only; it does not return a result to the caller.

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
