//! # Fact::Upstream::EffectClaims::Array: the array behind a reference or bare expression
//!
//! ## Contract
//!
//! - `Fn(&Expr) -> Option<&ExprArray>`: the array of an `&[...]` reference or a
//!   bare `[...]` expression.
//! - Refuses any other expression with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Unwraps references recursively; a call or identifier returning an array
//!   answers `None`.

/// The array behind an `&[...]` or `[...]` expression.
pub fn Fn(Expression:&Expr) -> Option<&syn::ExprArray> {

	match Expression {
		Expr::Reference(Each) => Fn(&Each.expr),

		Expr::Array(Each) => Some(Each),

		_ => None,
	}
}

use syn::Expr;
