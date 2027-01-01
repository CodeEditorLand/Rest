//! # Apply::Refusal: one contract that could not be realised

/// One contract that could not be realised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyRefusal {

	/// The module the contract named, as the walk saw it.
	pub Module: String,

	/// Why it was refused.
	pub Reason: String,
}
