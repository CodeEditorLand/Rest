//! # Exclude::Kind: how an exclusion family matches
//!
//! ## Contract
//!
//! - `ExcludeKindEnum`: how a family matches - `Path` (path glob), `Entry` (file name) or
//!   `Content` (text in the module).
//!
//! ## Limits
//!
//! - Nothing beyond the three kinds.

/// How a family matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExcludeKindEnum {

	/// Patterns are paths inside the module root.
	Path,

	/// Patterns are file names; the module's name must equal one.
	Entry,

	/// Patterns are text that must appear in the module.
	Content,
}
