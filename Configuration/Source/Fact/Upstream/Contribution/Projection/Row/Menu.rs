//! # Fact::Upstream::Contribution::Projection::Row::Menu: one menu item row
//!
//! ## Contract
//!
//! - `Struct`: one menu item row; fields carry the typed values named by the
//!   original row contract.
//!
//! ## Limits
//!
//! - Data declaration only; folding, classification and rendering live in
//!   sibling leaves.

/// One menu item from a built-in extension manifest or the source scan.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Struct {
	pub Menu: String,

	pub Command: String,

	pub Group: String,

	pub When: String,

	pub Owner: String,

	pub Module: String,

	pub Line: u64,
}
