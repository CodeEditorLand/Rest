//! # CLI::Summary: what the walk collected
//!
//! ## What this is
//!
//! The one line the default path prints after a walk: how many entries
//! produced a result.
//!
//! ## Why it exists
//!
//! Both orders end here, so the number is printed once, from the same
//! place, and a change to the summary cannot make the parallel and
//! sequential paths disagree.
//!
//! ## What it refuses
//!
//! - A per-entry line: a large tree would print thousands of lines for one
//!   build, so the count is the report.
//! - A claim of compilation: it prints what the builders returned, not what
//!   they were asked to build.
//! - A second printer: `Parallel` and `Sequential` both end in this call.

/// Print how many results the walk collected.
pub fn Fn(Output:Vec<(String, String)>) {
	println!("Processed {} files", Output.len());
}
