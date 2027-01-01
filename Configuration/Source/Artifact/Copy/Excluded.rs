//! # Artifact::Copy::Excluded: whether a relative path is excluded
//!
//! ## Contract
//!
//! - `Fn(&Path, &[String]) -> bool`: whether a relative path carries a declared
//!   exclusion (mechanism: `Modules::Exclusions::Matches`).
//! - Three forms: `*.ext` matches a file name ending in `.ext`; `name/` matches
//!   any path segment equal to `name`; anything else is a substring of the
//!   slash-normalised relative path.
//!
//! ## Limits
//!
//! - Exclusions are declared patterns, not glob expressions.

/// Whether a relative path carries a declared exclusion.
pub(super) fn Fn(Relative: &Path, Patterns: &[String]) -> bool {

	crate::Modules::Exclusions::Matches(Relative, Patterns)
}

use std::path::Path;
