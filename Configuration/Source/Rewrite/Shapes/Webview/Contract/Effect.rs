//! # Rewrite::Shapes::Webview::Contract::Effect: what one webview transform did

/// What one webview transform did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractEffectEnumType {
	/// The module with at least one patch applied.
	Rewritten(String),

	/// Every patch's marker was already present.
	Satisfied,

	/// A patch could not apply because its anchor is absent.
	Refused(String),
}

use regex::Regex;
