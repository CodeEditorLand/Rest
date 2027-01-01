//! # Fact::Analysis::Match::Collector: collect fact hits from one program
//!
//! ## Contract
//!
//! - `MatchCollectorRow`: the full source text, its line index, the fact kind
//!   rows, the hits collected so far, the constant table, the helper table, the
//!   enclosing top-level function and the function nesting depth.
//!
//! ## Limits
//!
//! - It is private to the `Match` module tree.

pub mod Find;

pub mod ImplVisit;

/// Collects fact hits from one program.
pub(crate) struct MatchCollectorRow<'a> {
	pub(crate) Text: &'a str,

	pub(crate) Lines: super::Extract::Index::ExtractIndexRow,

	pub(crate) Kinds: &'a [Store::Knowledge::FactKind::Type],

	pub(crate) Out: Vec<super::Hit::MatchHit>,

	pub(crate) Consts: bbtree::unsync::BBTreeMap<String, String>,

	pub(crate) Helpers: super::Helper::Helpers::HelperHelpers,

	pub(crate) Current: Option<(String, Vec<String>)>,

	pub(crate) Depth: usize,
}
