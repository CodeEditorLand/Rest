//! # Realize::Outcome: what one module became

/// What one module became.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RealizeOutcomeEnum {

	/// The module's new text.
	Realized(String),

	/// A family owns the module and its text is already correct.
	Unchanged,

	/// No family owns the module.
	NotOwned,

	/// A family owns the module and could not realise it.
	Refused(String),
}
