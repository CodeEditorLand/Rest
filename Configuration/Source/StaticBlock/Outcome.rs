//! # StaticBlock::Outcome: what one rewrite did

/// What one rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {

	/// The module with the references rewritten.
	Rewritten(String),

	/// The marker was already present.
	AlreadyPresent,

	/// No static block referred to its own class.
	Absent,
}
