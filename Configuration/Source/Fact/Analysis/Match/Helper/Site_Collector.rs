//! # Fact::Analysis::Match::Helper::Site_Collector: collect helper call sites
//!
//! ## Contract
//!
//! - `HelperSite_Collector`: the call-site visitor for the helper pre-pass -
//!   the source text, its line index, the helper parameter table, the constant
//!   table and the sites collected so far.
//!
//! ## Limits
//!
//! - It is private to the `Match` module tree.

pub mod ImplVisit;

/// The call-site visitor for the helper pre-pass.
pub(crate) struct HelperSite_Collector<'a> {
	pub(crate) Text: &'a str,

	pub(crate) Lines: &'a super::super::Extract::Index::ExtractIndexRow,

	pub(crate) Params: &'a bbtree::unsync::BBTreeMap<String, Vec<String>>,

	pub(crate) Consts: &'a bbtree::unsync::BBTreeMap<String, String>,

	pub(crate) Sites: &'a mut Vec<(String, super::Site::HelperSite)>,
}
