//! # Fact::Upstream::Constants::Resolve: one constant expression through the table
//!
//! ## Contract
//!
//! - `Fn(&Expression, &BBTreeMap) -> Option<String>`: resolves a string
//!   literal, a template (`Template::Fn`), a constant identifier, `a + b` or a
//!   parenthesised expression through the constant table.
//! - Refuses an identifier absent from the table and any other expression with
//!   `None` (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - No general expression evaluation: only literals, templates, identifiers,
//!   `+` concatenation and parentheses resolve.
//! - Addition is string concatenation; a numeric operand resolves only if the
//!   table holds a string for it.

/// Resolve one constant expression through the constant table.
pub fn Fn(
	Expression:&Expression<'_>,

	Constants:&BBTreeMap<String, String>,
) -> Option<String> {

	match Expression {
		Expression::StringLiteral(Lit) => {
			Lit.value.as_str().map(|Each| Each.to_string())
		},

		Expression::TemplateLiteral(Lit) => super::Template::Fn(Lit, Constants),

		Expression::Identifier(Ident) => {
			Constants.get(Ident.name.as_str()).cloned()
		},

		Expression::BinaryExpression(Bin)

			if matches!(Bin.operator, BinaryOperator::Addition) =>
		{
			let Left = Fn(&Bin.left, Constants)?;

			let Right = Fn(&Bin.right, Constants)?;

			Some(format!("{Left}{Right}"))
		},

		Expression::ParenthesizedExpression(Paren) => {
			Fn(&Paren.expression, Constants)
		},

		_ => None,
	}
}

use bbtree::unsync::BBTreeMap;

use Syntactic::TypeScript::Oxc::Ast::ast::{BinaryOperator, Expression};
