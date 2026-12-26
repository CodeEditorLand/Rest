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
//! - It tries every suffix of the module path.

/// A pattern may begin at any segment of the module path.
pub(super) fn Fn(Module:&[&str], Pattern:&[&str]) -> bool {

	match Pattern.is_empty() {
		true => {
			return true;
		},

		false => {},
	}

	match Segments::Fn(Module, Pattern) {
		true => true,

		false => {
			match Module.is_empty() {
				true => false,

				false => Fn(&Module[1..], Pattern),
			}
		},
	}
}

use super::Segments;
