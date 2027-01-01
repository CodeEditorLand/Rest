//! # Fact::Member::Menus::Collector: collect menu item appends
//!
//! ## Contract
//!
//! - `MenusCollectorRow`: the full source text, its line index, the constant
//!   table and the menu rows collected so far.
//!
//! ## Limits
//!
//! - It is private to the `Menus` module tree.

pub mod Append_Array;

pub mod Append_Many;

pub mod Append_One;

pub mod ImplVisit;

pub mod Push;

/// Collects menu item appends from anywhere in a module.
pub(super) struct MenusCollectorRow<'a, 'c> {
	pub(super) Text: &'a str,

	pub(super) Lines:
		crate::Fact::Analysis::Match::Extract::Index::ExtractIndexRow,

	pub(super) Consts: &'c bbtree::unsync::BBTreeMap<String, String>,

	pub(super) Out: Vec<Store::Inventory::Menu::Type>,
}
