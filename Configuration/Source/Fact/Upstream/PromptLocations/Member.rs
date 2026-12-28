//! # Fact::Upstream::PromptLocations::Member: the member name a source/storage names
//!
//! ## Contract
//!
//! - `Fn(&Expression) -> Option<String>`: the property name of a static member
//!   expression (`PromptStorage.Global`) or the name of a bare identifier.
//! - Refuses any other expression with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Reads the member name only; the object it is read from is not resolved.
//! - A computed member answers `None`.

/// The member name a `source` or `storage` expression names.
pub fn Fn(Expression:&Expression<'_>) -> Option<String> {

	match Expression {
		Expression::StaticMemberExpression(Each) => {
			Some(Each.property.name.as_str().to_string())
		},

		Expression::Identifier(Each) => Some(Each.name.as_str().to_string()),

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
