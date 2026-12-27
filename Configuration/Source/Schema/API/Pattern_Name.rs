//! # Schema::API::Pattern_Name: binding pattern name
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Text>) -> String`: returns the exact identifier name for a
//!   `BindingIdentifier`, otherwise the whitespace-collapsed source slice of
//!   the pattern.
//!
//! ## Limits
//!
//! - Never fails: a destructured pattern falls back to its source text, which
//!   is not a single identifier.

/// Reads the exact binding name or the pattern's source text.
pub fn Fn(Pattern:&BindingPattern<'_>, Text:&str) -> String {
	match Pattern {
		BindingPattern::BindingIdentifier(Identifier) => {
			Identifier.name.to_string()
		},

		_ => crate::Schema::Collect::Slice::Fn(Text, Pattern.span()),
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::BindingPattern;
use Syntactic::TypeScript::Oxc::GetSpan;
