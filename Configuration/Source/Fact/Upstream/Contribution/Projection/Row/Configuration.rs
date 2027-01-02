//! # Fact::Upstream::Contribution::Projection::Row::Configuration: one projected configuration key row
//!
//! ## Contract
//!
//! - `Struct`: one projected configuration key row; fields carry the typed
//!   values named by the original row contract.
//!
//! ## Limits
//!
//! - Data declaration only; folding, classification and rendering live in
//!   sibling leaves.

/// One configuration key projected from the existing configuration model.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Struct {
	pub Key: String,

	pub Type: String,

	pub Scope: String,

	pub Extension: String,

	pub Source: String,

	pub Has_Default: bool,
}
