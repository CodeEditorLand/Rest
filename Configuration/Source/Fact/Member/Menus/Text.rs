//! # Fact::Member::Menus::Text: the text value of one expression
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Expression) -> String`: a string literal's value, else the
//!   expression's trimmed source text (`Source::Fn`).
//! - Refuses nothing: a non-literal expression answers its source text.
//!
//! ## Limits
//!
//! - Does not resolve constants or fold expressions: an identifier answers its
//!   own name.
//! - A string literal with an invalid escape answers its source text.

/// A string literal's value, else the expression's trimmed source text.
pub fn Fn(Text: &str, Expr: &Expression<'_>) -> String {
	match Expr {
		Expression::StringLiteral(Lit) => {
			Lit.value
				.as_str()
				.map(str::to_string)
				.unwrap_or_else(|| super::Source::Fn(Text, Expr))
		},

		_ => super::Source::Fn(Text, Expr),
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
