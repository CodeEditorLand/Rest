//! # NLS::Replace::Rewrite::Collector: collect calls the bundle translates
//!
//! ## Contract
//!
//! - `RewriteCollectorRow`: the source text, the bundle and the replaced call
//!   spans collected so far.
//!
//! ## Limits
//!
//! - It is private to the `Replace` module tree.

pub mod ImplVisit;

pub mod Replacement;

/// Collects the calls whose key the bundle translates.
pub(crate) struct RewriteCollectorRow<'a> {
	pub(crate) Source: &'a str,

	pub(crate) Bundle: &'a bbtree::unsync::BBTreeMap<String, String>,

	pub(crate) Hits: Vec<super::super::Contract::Hit::ContractHitRow>,
}
