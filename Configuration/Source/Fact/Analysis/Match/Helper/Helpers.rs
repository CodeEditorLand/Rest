//! # Fact::Analysis::Match::Helper::Helpers: same-file helper functions and call sites
//!
//! ## Contract
//!
//! - `HelperHelpers`: same-file top-level helper functions: each parameter name
//!   list and the call sites that pass a key into it.
//!
//! ## Limits
//!
//! - One level only: a parameter forwarded through another call or object field
//!   is not followed.

/// Same-file top-level helper functions: each parameter name list and the
/// call sites that pass a key into it.
pub(crate) struct HelperHelpers {
	pub(crate) Params: bbtree::unsync::BBTreeMap<String, Vec<String>>,

	pub(crate) Sites: Vec<(String, super::Site::HelperSite)>,
}
