//! # Fact::Upstream::Contribution::Projection::Row::View: one view declaration row
//!
//! ## Contract
//!
//! - `Struct`: one view declaration row; fields carry the typed values named by
//!   the original row contract.
//!
//! ## Limits
//!
//! - Data declaration only; folding, classification and rendering live in
//!   sibling leaves.

/// One view declaration from a manifest or the source scan.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Struct {
	pub ID: String,

	pub Container: String,

	pub Name: String,

	pub When: String,

	pub Owner: String,

	pub Module: String,

	pub Line: u64,
}
