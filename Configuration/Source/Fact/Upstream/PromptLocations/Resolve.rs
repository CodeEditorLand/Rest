//! # Fact::Upstream::PromptLocations::Resolve: one path expression through the table
//!
//! ## Contract
//!
//! - `Fn(&Expression, &BBTreeMap) -> Option<String>`: resolves a constant
//!   identifier, `a + b`, a parenthesised expression or a literal through the
//!   constant table.
//! - Refuses an identifier absent from the table and any other expression with
//!   `None` (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - No general expression evaluation: only identifiers, `+` concatenation,
//!   parentheses and literals resolve.
//! - Addition is string concatenation.

/// Resolve one path expression through the constant table.
pub fn Fn(
	Expression:&Expression<'_>,

	Constants:&BBTreeMap<String, String>,
) -> Option<String> {

	match Expression {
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

		Other => super::Literal::Fn(Other),
	}
}

use bbtree::unsync::BBTreeMap;

use Syntactic::TypeScript::Oxc::Ast::ast::{BinaryOperator, Expression};
