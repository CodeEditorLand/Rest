//! # Fact::Member::Enums::Collector: collect `(Enum.Member, value)` pairs
//!
//! ## Contract
//!
//! - `EnumsCollectorRow`: the pairs collected so far from one parsed program.
//!
//! ## Limits
//!
//! - It is private to the `Enums` module tree.

pub mod ImplVisit;

/// Collects `(Enum.Member, value)` pairs from one parsed program.
pub(super) struct EnumsCollectorRow {
	pub(super) Out: Vec<(String, String)>,
}
