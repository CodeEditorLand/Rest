//! # CLI::Run::Service::Record::Plain: report an optional table write
//!
//! ## Contract
//!
//! - `Fn(&str, Result<usize, String>)`: prints the success or failure line
//!   through `Require` and discards the returned error for optional passes.
//! - `MUST NOT` swallow a write failure: the error arm always prints the reason
//!   (mechanism: exhaustive `match` on `Result`).
//!
//! ## Limits
//!
//! - It prints only and does not return a result to the caller.

/// Report an optional table write that carries no coverage figures.
pub fn Fn(Name: &str, Outcome: Result<usize, String>) {
	let _ = Require::Fn(Name, Outcome);
}

use super::Require;
