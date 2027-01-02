//! # Rewrite::Contract::Outcome: what one rewrite did

/// What one rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractOutcomeEnumType {
	/// The module with the rewrite applied.
	Rewritten(String),

	/// The marker was already present.
	AlreadyPresent,

	/// The rewrite did not apply: construction absent, anchor ambiguous or
	/// stale, or module not owned.
	Absent,
}
