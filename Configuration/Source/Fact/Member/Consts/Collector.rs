//! # Fact::Member::Consts::Collector: collect `(NAME, value)` pairs
//!
//! ## Contract
//!
//! - `ConstsCollectorRow`: the pairs collected so far from one parsed program.
//!
//! ## Limits
//!
//! - It is private to the `Consts` module tree.

pub mod ImplVisit;

/// Collects `(NAME, value)` pairs from one parsed program.
pub(super) struct ConstsCollectorRow {
	pub(super) Out: Vec<(String, String)>,
}
