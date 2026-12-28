//! # Fact::Upstream::RouteShell::Row::Is_Row: whether a callee is the `Row` helper
//!
//! ## Contract
//!
//! - `Fn(&Expression) -> bool`: whether a call callee is the `Row` helper.
//!
//! ## Limits
//!
//! - Recognises only an identifier named `Row`.

/// Whether a call callee is the `Row` helper.
pub(super) fn Fn(Callee:&Expression<'_>) -> bool {

	match Callee {
		Expression::Identifier(Ident) => Ident.name.as_str() == "Row",

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
