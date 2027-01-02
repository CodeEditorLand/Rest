//! # Rewrite::Shapes::Terminal::Effect: what one terminal rewrite did

/// What one terminal rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalEffectEnum {
	/// The module with the method replaced.
	Rewritten(String),

	/// The marker was already present.
	Satisfied,

	/// The anchor could not be found.
	Refused(String),
}
