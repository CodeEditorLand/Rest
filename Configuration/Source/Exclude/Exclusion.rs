//! # Exclude::Exclusion: one exclusion family
//!
//! ## Contract
//!
//! - `ExcludeExclusion`: one family with its `Identity`, `Kind` and `Patterns`.
//!
//! ## Limits
//!
//! - The patterns are static data; nothing is deleted by pattern.

/// One exclusion family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExcludeExclusion {
	/// The family's name.
	pub Identity: &'static str,

	/// How its patterns match.
	pub Kind: Kind::ExcludeKindEnum,

	/// The patterns the family declares.
	pub Patterns: &'static [&'static str],
}

use super::Kind;
