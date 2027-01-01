//! # Fact::Analysis::Match::Form: whether a callee matches the declared form
//!
//! ## Contract
//!
//! - `Fn(<Form>, &Expression) -> bool`: `true` when the callee matches the
//!   declared form: `Member` for a static member callee, `Bare` for an
//!   identifier callee, and any other (or empty) form for every callee.
//! - `MUST` treat an empty form as "any" (mechanism: the catch-all arm).
//!
//! ## Limits
//!
//! - Compares the form spelling literally; an unknown form matches every callee
//!   rather than refusing.

/// Whether the callee matches the declared form (`Member`, `Bare` or any).
pub fn Fn(Form: &str, Callee: &Expression<'_>) -> bool {
	match Form {
		"Member" => matches!(Callee, Expression::StaticMemberExpression(_)),

		"Bare" => matches!(Callee, Expression::Identifier(_)),

		_ => true,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
