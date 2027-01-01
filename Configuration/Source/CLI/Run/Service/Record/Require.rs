//! # CLI::Run::Service::Record::Require: report a required pass
//!
//! ## Contract
//!
//! - `Fn(&str, Result<usize, String>) -> Result<(), String>`: prints
//!   `<name>\t<n> record(s) written` on success; on failure prints `not
//!   written: {why}` to stderr and returns `Err("<name>: {why}")` so a required
//!   pass can fail its caller.
//! - `MUST NOT` swallow a write failure (mechanism: exhaustive `match`).
//!
//! ## Limits
//!
//! - It prints the outcome and returns only the failure.

/// Report a required pass: print the outcome and return an error naming the
/// pass when it failed.
///
/// # Errors
///
/// Returns `<Name>: {why}` when the pass outcome is `Err`.
pub fn Fn(Name: &str, Outcome: Result<usize, String>) -> Result<(), String> {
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
