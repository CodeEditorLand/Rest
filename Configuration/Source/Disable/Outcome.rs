//! # Disable::Outcome: what one module's body should become

/// What one module's body should become.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisableOutcomeEnum {

	/// The module is disabled; this is its new body.
	Disabled(String),

	/// The module already carries the marker.
	AlreadyDisabled,

	/// No selection names this module.
	NotOwned,
}
