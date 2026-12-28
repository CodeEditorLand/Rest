//! # Fact::Upstream::RouteShell::Text: the string an expression holds
//!
//! ## Contract
//!
//! - `Fn(&Expression) -> Option<String>`: the string literal an expression is,
//!   when it is one.
//! - Refuses any other expression with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Reads string literals only; a template, identifier or call answers `None`.

/// The string an expression holds.
pub fn Fn(Expression:&Expression<'_>) -> Option<String> {

	match Expression {
		Expression::StringLiteral(Lit) => {
			Lit.value.as_str().map(str::to_string)
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
