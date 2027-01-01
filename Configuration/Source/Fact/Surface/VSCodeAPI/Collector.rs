//! # Fact::Surface::VSCodeAPI::Collector: collect `vscode.<namespace>.<member>` reads
//!
//! ## Contract
//!
//! - `VSCodeAPICollectorRow`: the full source text, its line index, the
//!   relative module path and the surfaces collected so far.
//!
//! ## Limits
//!
//! - It is private to the `VSCodeAPI` module tree.

pub mod ImplVisit;

/// Collects `vscode.<namespace>.<member>` reads as surface rows.
pub(super) struct VSCodeAPICollectorRow<'a> {
	pub(super) Text: &'a str,

	pub(super) Lines:
		crate::Fact::Analysis::Match::Extract::Index::ExtractIndexRow,

	pub(super) Relative: &'a str,

	pub(super) Out: Vec<Store::Inventory::Surface::Type>,
}
