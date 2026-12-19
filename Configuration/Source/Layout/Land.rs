//! # Layout::Land: the paths the `land` verb reads and writes
//!
//! ## What this is
//!
//! Land's own Element tree as a layout value: the repository root as the
//! dependency, `Element` as the source directory, and
//! `Element/Rest/Target/Land` as the destination.
//!
//! ## Why it exists
//!
//! `Layout::Default` names the pinned upstream editor Rest compiles for the
//! other Elements. The `land` verb compiles Land's own TypeScript Elements
//! with the same compiler, and those are three different paths - a second
//! value rather than a branch inside `Default`, so neither run can pick up
//! the other's root.
//!
//! ## What it refuses
//!
//! - An absolute path: every value is relative to the crate root, the same
//!   convention `Layout::Default` uses.
//! - A resolved path: the fields are the facts; a caller joins them.

use super::Struct;

/// The layout Land's own Element TypeScript is compiled with.
pub fn Fn() -> Struct {
	Struct {
		Dependency:"../..",

		Extension:"extensions",

		Out:"out",

		Source:"Element",

		Target:"../Rest/Target/Land",
	}
}
