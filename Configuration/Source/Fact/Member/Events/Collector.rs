//! # Fact::Member::Events::Collector: collect event members from one program
//!
//! ## Contract
//!
//! - `EventsCollectorRow`: the full source text, the events collected so far,
//!   the open service and the member nesting depth.
//!
//! ## Limits
//!
//! - It is private to the `Events` module tree.

pub mod ImplVisit;

pub mod Key_Name;

pub mod Line;

pub mod Push;

pub mod Slice;

/// Collects event members from one parsed program.
pub(super) struct EventsCollectorRow<'a> {
	pub(super) Text: &'a str,

	pub(super) Out: Vec<Store::Lifecycle::Event::Type>,

	pub(super) Service: String,

	pub(super) Depth: u32,
}
