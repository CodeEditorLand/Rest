//! # Exclude::Pattern::Anchored: a pattern may start at any segment
//!
//! ## Contract
//!
//! - `Fn(&[&str], &[&str]) -> bool`: a pattern may begin at any segment of the
//!   module path.
//! - `MUST NOT` panic on an empty pattern: `Anchored` answers `true` for it
//!   (mechanism: `Pattern.is_empty` guard).
//!
//! ## Limits
//!
//! - It tries every suffix of the module path with an iterative loop.

/// A pattern may begin at any segment of the module path.
pub(super) fn Fn(Module: &[&str], Pattern: &[&str]) -> bool {
	if Pattern.is_empty() {
		return true;
	}

	for Start in 0..=Module.len() {
		if Segments::Fn(&Module[Start..], Pattern) {
			return true;
		}
	}

	false
}

use super::Segments;
