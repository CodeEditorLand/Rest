//! # Fact::Upstream::RouteShell::Boolean: the boolean an expression holds
//!
//! ## Contract
//!
//! - `Fn(&Expression) -> Option<bool>`: the boolean literal an expression is,
//!   when it is one.
//! - Refuses any other expression with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Reads boolean literals only; an identifier or call answers `None`.

/// The boolean an expression holds.
pub fn Fn(Expression:&Expression<'_>) -> Option<bool> {

	match Expression {
		Expression::BooleanLiteral(Lit) => Some(Lit.value),

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
