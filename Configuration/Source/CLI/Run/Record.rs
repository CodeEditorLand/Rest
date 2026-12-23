//! # CLI::Run::Record: one way a store table write is reported
//!
//! ## Contract
//!
//! - `Require(&str, Result<usize, String>) -> Result<(), String>`: prints
//!   `<name>\t<n> record(s) written` on success; on failure prints `not
//!   written: {why}` to stderr and returns `Err("<name>: {why}")` so a
//!   required pass can fail its caller.
//! - `Plain(&str, Result<usize, String>)`: prints the same success or failure
//!   line through `Require` and discards the returned error for optional
//!   passes.
//! - `Scoped(&str, Result<usize, String>, usize, usize)`: prints `<name>\t<n>
//!   record(s) written (s scanned, k skipped)` on success, or `not written:
//!   {why}` to stderr on failure.
//! - `MUST NOT` swallow a write failure: the error arm always prints the reason
//!   (mechanism: exhaustive `match` on `Result`).
//!
//! ## Limits
//!
//! - `Plain` and `Scoped` print only and do not return a result to the caller;
//!   `Require` is the only arm that propagates the failure.

/// Report a required pass: print the outcome and return an error naming the
/// pass when it failed.
///
/// # Errors
///
/// Returns `<Name>: {why}` when the pass outcome is `Err`.
pub fn Require(
	Name:&str,

	Outcome:Result<usize, String>,
) -> Result<(), String> {
	match Outcome {
		Ok(Count) => {
			println!("{Name}\t{Count} record(s) written");

			Ok(())
		},

		Err(Why) => {
			eprintln!("not written: {Why}");

			Err(format!("{Name}: {Why}"))
		},
	}
}

/// Report an optional table write that carries no coverage figures.
pub fn Plain(Name:&str, Outcome:Result<usize, String>) {
	let _ = Require(Name, Outcome);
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
