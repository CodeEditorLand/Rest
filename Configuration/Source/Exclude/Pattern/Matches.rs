//! # Exclude::Pattern::Matches: match one module path as a glob
//!
//! ## Contract
//!
//! - `Fn(<Module>, <Pattern>) -> bool`: normalises `\` to `/` and calls
//!   `PathMatch`.
//!
//! ## Limits
//!
//! - Pattern syntax is not validated; every character other than `*` is
//!   literal.

/// Whether one module path matches one pattern, as a glob.
pub fn Fn(Module: &str, Pattern: &str) -> bool {
	PathMatch::Fn(&Spatial::Path::Slash::Fn(Module), Pattern)
}

use super::PathMatch;
