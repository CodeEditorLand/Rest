//! # Exclude::Pattern::Segments: segment-wise glob matching
//!
//! ## Contract
//!
//! - `Fn(&[&str], &[&str]) -> bool`: segment-wise glob matching over `*`, `**`
//!   and a trailing `*` subtree.
//!
//! ## Limits
//!
//! - A trailing `*` segment matches a whole subtree (`dir/*` means everything
//!   under `dir`), broader than esbuild's single-segment `*`.

/// Segment-wise glob matching.
pub(super) fn Fn(Module:&[&str], Pattern:&[&str]) -> bool {

	// A trailing `*` is a subtree in this data set: the historic patterns use
	// it to mean "everything under this directory", and reading it as one
	// segment would silently drop matches that were intended.
	if Pattern == ["*"] {
		return true;
	}

	match Pattern.first() {
		None => {
			return Module.is_empty();
		},

		Some(&"**") => {
			match Fn(Module, &Pattern[1..]) {
				true => true,

				false => {
					match Module.is_empty() {
						true => false,

						false => Fn(&Module[1..], Pattern),
					}
				},
			}
		},

		Some(Each) => {
			match Module.first() {
				None => false,

				Some(Name) => {
					Segment::Fn(Name, Each) && Fn(&Module[1..], &Pattern[1..])
				},
			}
		},
	}
}

use super::Segment;
