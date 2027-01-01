//! # Expose::Patch::Outcome: what happened to one module

/// What happened to one module.
pub enum PatchOutcomeEnum {

	/// The module was patched.
	Rewritten(String),

	/// The module already carried the injection, or had no anchor.
	Unchanged,
}
