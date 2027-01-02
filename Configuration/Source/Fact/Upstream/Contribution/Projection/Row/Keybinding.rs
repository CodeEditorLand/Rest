//! # Fact::Upstream::Contribution::Projection::Row::Keybinding: one keybinding row
//!
//! ## Contract
//!
//! - `Struct`: one keybinding row; fields carry the typed values named by the
//!   original row contract.
//!
//! ## Limits
//!
//! - Data declaration only; folding, classification and rendering live in
//!   sibling leaves.

/// One keybinding from a built-in extension manifest or the source scan.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Struct {
	pub Command: String,

	pub Key: String,

	pub When: String,

	pub Platform: String,

	pub Owner: String,

	pub Module: String,

	pub Line: u64,
}
