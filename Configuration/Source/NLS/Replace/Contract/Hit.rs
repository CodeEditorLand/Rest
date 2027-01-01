//! # NLS::Replace::Contract::Hit: one replaced call span
//!
//! ## Contract
//!
//! - `ContractHitRow`: one replaced call span: its byte `Start` and `End` and
//!   the `Replacement` text.
//!
//! ## Limits
//!
//! - The span is the whole call expression.

/// One replaced call span.
pub(crate) struct ContractHitRow {
	pub(crate) Start: usize,

	pub(crate) End: usize,

	pub(crate) Replacement: String,
}
