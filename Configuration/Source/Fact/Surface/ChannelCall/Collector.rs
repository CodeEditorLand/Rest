//! # Fact::Surface::ChannelCall::Collector: collect channel-call surfaces
//!
//! ## Contract
//!
//! - `ChannelCallCollectorRow`: the full source text, its line index, the
//!   relative module path, the enum table and the surfaces collected so far.
//!
//! ## Limits
//!
//! - It is private to the `ChannelCall` module tree.

pub mod ImplVisit;

/// Collects channel-call surfaces from one program.
pub(super) struct ChannelCallCollectorRow<'a> {
	pub(super) Text: &'a str,

	pub(super) Lines:
		crate::Fact::Analysis::Match::Extract::Index::ExtractIndexRow,

	pub(super) Relative: &'a str,

	pub(super) Enums: &'a bbtree::unsync::BBTreeMap<String, String>,

	pub(super) Out: Vec<Store::Inventory::Surface::Type>,
}
