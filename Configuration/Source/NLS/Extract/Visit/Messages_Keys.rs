//! # NLS::Extract::Visit::Messages_Keys: collect default messages in order
//!
//! ## Contract
//!
//! - `VisitMessages_Keys`: the default messages collected so far, in source
//!   order.
//!
//! ## Limits
//!
//! - It is private to the `Extract` module tree.

pub mod ImplVisit;

/// Collects the default message of every `localize` / `localize2` call in
/// source order, including repeats.
pub(crate) struct VisitMessages_Keys {
	pub(crate) Entries: Vec<String>,
}
