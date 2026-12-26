//! # CLI::Path::Summary: what the walk collected
//!
//! ## Contract
//!
//! - `Fn(Output: Vec<(String, String)>)`: prints `Processed {n} files` where
//!   `n` is the number of collected results.
//! - `MUST` print only the count, never per-entry lines or failure detail.
//!
//! ## Limits
//!
//! - It reports what the builders returned, not how many files were asked for
//!   or which failed.

/// Print how many results the walk collected.
pub fn Fn(Output:Vec<(String, String)>) {

	println!("Processed {} files", Output.len());
}
