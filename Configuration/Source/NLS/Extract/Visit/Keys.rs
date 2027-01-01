//! # NLS::Extract::Visit::Keys: collect `localize` key-default pairs
//!
//! ## Contract
//!
//! - `VisitKeys`: the key-to-default map collected so far.
//!
//! ## Limits
//!
//! - It is private to the `Extract` module tree.

pub mod ImplVisit;

/// Collects `localize` / `localize2` calls from anywhere in a module.
pub(crate) struct VisitKeys {

	pub(crate) Entries:bbtree::unsync::BBTreeMap<String, String>,
}
