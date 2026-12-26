//! # Fact::Upstream::Constants::Matches: whether a path is a pointer file
//!
//! ## Contract
//!
//! - `Fn(<Relative>) -> bool`: `true` when the root-relative path ends with one
//!   of the `Pointers::Const` suffixes.
//! - `MUST` match by suffix against the same list `Fn` reads (mechanism:
//!   `Pointers::Const`).
//!
//! ## Limits
//!
//! - A suffix match is not a path resolution: a same-named file elsewhere
//!   matches too.
//! - Case-sensitive.

/// Whether the root-relative path matches one of the pointer files.
pub fn Fn(Relative:&str) -> bool {

	super::Pointers::Const.iter().any(|(Suffix, _)| Relative.ends_with(Suffix))
}
