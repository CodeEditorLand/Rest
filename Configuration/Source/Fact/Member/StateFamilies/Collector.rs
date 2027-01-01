//! # Fact::Member::StateFamilies::Collector: collect const state enums
//!
//! ## Contract
//!
//! - `StateFamiliesCollectorRow`: the full source text and the state families
//!   collected so far.
//!
//! ## Limits
//!
//! - It is private to the `StateFamilies` module tree.

pub mod ImplVisit;

pub mod Line;

pub mod Slice;

/// Collects const state enums whose names carry a state suffix.
pub(super) struct StateFamiliesCollectorRow<'a> {
	pub(super) Text: &'a str,

	pub(super) Out: Vec<Store::Lifecycle::StateFamily::Type>,
}
