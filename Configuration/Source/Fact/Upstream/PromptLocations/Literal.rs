//! # Fact::Upstream::PromptLocations::Literal: the string a literal or plain template holds
//!
//! ## Contract
//!
//! - `Fn(&Expression) -> Option<String>`: a string literal's value, or the
//!   cooked text of a substitution-free template literal.
//! - Refuses any other expression, and a template with substitutions, with
//!   `None` (mechanism: `match` guard).
//!
//! ## Limits
//!
//! - Reads literals and substitution-free templates only; a template with an
//!   expression answers `None`.

/// The string a literal or substitution-free template holds.
pub fn Fn(Expression:&Expression<'_>) -> Option<String> {

	match Expression {
		Expression::StringLiteral(Lit) => {
			Lit.value.as_str().map(|Each| Each.to_string())
		},

		Expression::TemplateLiteral(Template)

			if Template.expressions.is_empty() =>
		{
			Template
				.quasis
				.first()
				.and_then(|Each| Each.value.cooked)
				.and_then(|Each| Each.as_str())
				.map(str::to_string)
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
