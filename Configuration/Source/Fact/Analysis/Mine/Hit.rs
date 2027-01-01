//! # Fact::Analysis::Mine::Hit: one unclaimed call motif
//!
//! ## Contract
//!
//! - `MineHitRow`: one motif occurrence in one module: `Motif` (callee name)
//!   and `Line` (1-based line of the call).
//! - `MUST` carry the line of the call itself (mechanism: `Line`).
//!
//! ## Limits
//!
//! - Holds only the callee name and line; no argument or receiver text.
//! - Does not say whether the motif is claimed by a `FactKind`.

/// One motif occurrence in one module.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MineHitRow {
	/// The callee name of the call.
	pub Motif: String,

	/// The 1-based line of the call.
	pub Line: u32,
}
