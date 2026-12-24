//! # Rewrite::Shapes::Webview::Contract::Effect

use regex::Regex;


/// What one webview transform did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	/// The module with at least one patch applied.
	Rewritten(String),

	/// Every patch's marker was already present.
	Satisfied,

	/// A patch could not apply because its anchor is absent.
	Refused(String),
}
