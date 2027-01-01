//! # Exclude::Pattern::EntryMatch: match one file name
//!
//! ## Contract
//!
//! - `Fn(<Module>, <Pattern>) -> bool`: compares the last path segment with the
//!   pattern's leading `/` trimmed.
//!
//! ## Limits
//!
//! - It compares the last segment only.

/// Whether one file name matches one entry pattern.
pub fn Fn(Module: &str, Pattern: &str) -> bool {
	Module.rsplit('/').next().unwrap_or("") == Pattern.trim_start_matches('/')
}
