//! # Layout::Land: the paths the `land` verb reads and writes
//!
//! ## Contract
//!
//! - `Fn() -> Struct`: Land's own Element tree as a layout value - repository
//!   root `../..` as dependency, `Element` as source,
//!   `Element/Rest/Target/Land` as target.
//!
//! ## Limits
//!
//! - Every value is relative to the crate root; the fields are facts and a
//!   caller joins them.
//! - Does not resolve or validate a path.
//!
//! Because: `Layout::Default` names the pinned upstream editor; a second value
//! rather than a branch inside `Default` keeps either run from picking up the
//! other's root.

/// The layout Land's own Element TypeScript is compiled with.
pub fn Fn() -> RestLayoutRow {
	RestLayoutRow {
		Dependency: "../..",

		Extension: "extensions",

		Out: "out",

		Source: "Element",

		Target: "../Rest/Target/Land",
	}
}

use super::RestLayoutRow;
