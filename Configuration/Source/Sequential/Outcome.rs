//! # Sequential::Outcome: what one rewrite did

/// What one rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SequentialOutcomeEnum {

	/// The module replaced by a sequential loader.
	Rewritten(String),

	/// Nothing to do: bundled, or no side-effect imports.
	Unchanged,

	/// The module could not be rewritten.
	Refused(String),
}
