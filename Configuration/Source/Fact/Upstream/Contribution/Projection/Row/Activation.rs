//! # Fact::Upstream::Contribution::Projection::Row::Activation: one activation event row
//!
//! ## Contract
//!
//! - `Struct`: one activation event row; fields carry the typed values named by
//!   the original row contract.
//!
//! ## Limits
//!
//! - Data declaration only; folding, classification and rendering live in
//!   sibling leaves.

/// One activation event declared by a built-in extension manifest.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Struct {
	pub Event: String,

	pub Owner: String,
}
