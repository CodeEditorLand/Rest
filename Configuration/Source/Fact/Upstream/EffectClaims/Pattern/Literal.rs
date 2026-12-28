//! # Fact::Upstream::EffectClaims::Literal: the string literal an expression is
//!
//! ## Contract
//!
//! - `Fn(&Expr) -> Option<String>`: the string literal an expression is, when
//!   it is one.
//! - Refuses any other expression, or a non-string literal, with `None`
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Reads string literals only; a call, path or macro answers `None`.

/// The string literal an expression is, when it is one.
pub fn Fn(Expression:&Expr) -> Option<String> {

	match Expression {
		Expr::Lit(Each) => {
			match &Each.lit {
				Lit::Str(Value) => Some(Value.value()),

				_ => None,
			}
		},

		_ => None,
	}
}

use syn::{Expr, Lit};
