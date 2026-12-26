//! # Fact::Upstream::EffectClaims::IsMethod: whether an expression is a named binding
//!
//! ## Contract
//!
//! - `Fn(&Expr, <Name>) -> bool`: `true` when the expression is a path whose
//!   last segment is the identifier `<Name>`.
//! - Refuses any non-path expression with `false` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Compares the last path segment only; a fully qualified path matches by its
//!   tail.
//! - Case-sensitive.

/// Whether an expression is the named binding.
pub fn Fn(Expression:&Expr, Name:&str) -> bool {

	match Expression {
		Expr::Path(Each) => {
			match Each.path.segments.last() {
				Some(Value) => Value.ident == Name,

				None => false,
			}
		},

		_ => false,
	}
}

use syn::Expr;
