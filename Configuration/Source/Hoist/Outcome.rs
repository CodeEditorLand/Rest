//! # Hoist::Outcome: what one hoist did

/// What one hoist did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoistOutcomeEnum {

	/// The module with its declarations moved to the front.
	Hoisted(String),

	/// The marker was already present.
	AlreadyPresent,

	/// No top-level function declaration.
	Absent,
}
