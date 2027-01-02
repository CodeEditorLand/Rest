//! # Fact::Upstream::Contribution::Projection::Row::When_Clause: one unique when-clause row
//!
//! ## Contract
//!
//! - `Struct`: one unique when-clause row; fields carry the typed values named
//!   by the original row contract.
//!
//! ## Limits
//!
//! - Data declaration only; folding, classification and rendering live in
//!   sibling leaves.

/// One unique when-clause with the kind and subject that use it.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Struct {
	pub Expression: String,

	pub Kind: String,

	pub Subject: String,

	pub Owner: String,
}
