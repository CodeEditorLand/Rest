//! # Fact::Upstream::Contribution::Projection::Row::Route_Row: one typed route row supplied to the pure derivation
//!
//! ## Contract
//!
//! - `Struct`: one typed route row supplied to the pure derivation; fields
//!   carry the typed values named by the original row contract.
//!
//! ## Limits
//!
//! - Data declaration only; folding, classification and rendering live in
//!   sibling leaves.

/// One typed `Store::Contract::Route` row supplied to the pure derivation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	pub Command: String,

	pub Handler: String,

	pub Owner: String,

	pub Capability: String,

	pub State: String,
}
