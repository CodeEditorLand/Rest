//! # Fact::Analysis::Match::Helper::Site: one same-file call site of a helper function
//!
//! ## Contract
//!
//! - `HelperSite`: one same-file call site of a helper function: its line and
//!   each argument resolved to a string key.
//!
//! ## Limits
//!
//! - An argument that does not resolve to a string key stays `None`.

/// One same-file call site of a helper function: its line and each argument
/// resolved to a string key.
pub(crate) struct HelperSite {
	pub(crate) Line: u32,

	pub(crate) Args: Vec<Option<String>>,
}
