//! # Fact::Declaration::Services::Names_Collector: collect referenced identifier names
//!
//! ## Contract
//!
//! - `ServicesNames_Collector`: the referenced identifier names seen so far.
//!
//! ## Limits
//!
//! - It is private to the `Services` module tree.

pub mod ImplVisit;

/// Collects the referenced identifier names in one walk.
pub(super) struct ServicesNames_Collector {
	pub(super) Names: bbtree::unsync::BBTreeSet<String>,
}
