//! # Fact::Analysis::Match::Callee: the callee name of a call expression
//!
//! ## Contract
//!
//! - `Fn(&Expression) -> Option<String>`: the name of a bare identifier callee
//!   or the property name of a static member callee.
//! - Refuses any other callee expression with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Reads one level only: a call chain (`a.b().c`) yields the last property of
//!   the outer static member.
//! - A computed member or parenthesised callee answers `None`.

/// The callee name for an identifier or static member call.
pub fn Fn(Callee:&Expression<'_>) -> Option<String> {

	match Callee {
		Expression::Identifier(One) => Some(One.name.to_string()),

		Expression::StaticMemberExpression(One) => {
			Some(One.property.name.to_string())
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
