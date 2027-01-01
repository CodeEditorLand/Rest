//! # Receipt::Receipt: one realisation, as evidence

/// One realisation, as evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptReceiptRow {
	/// What was realised: a module identity or a contract identity.
	pub Subject: String,

	/// The payload's digest.
	pub Payload: String,

	/// The output's digest.
	pub Output: String,
}
