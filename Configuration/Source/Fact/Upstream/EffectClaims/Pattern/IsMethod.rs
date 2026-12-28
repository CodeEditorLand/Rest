//! # Fact::Upstream::EffectClaims::IsMethod: whether an expression is a named binding
//!
//! ## Contract
//!
//! - `Fn(&Expr, <Name>) -> bool`: `true` when the expression is a path whose
//!   last segment is the identifier `<Name>`, or the `.as_str()` method call
//!   on that path (`match MethodName.as_str()` is the same binding).
//! - Refuses any other expression with `false` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Compares the last path segment only; a fully qualified path matches by its
//!   tail. Only the `as_str` borrow is recognised as a binding read.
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

		Expr::MethodCall(Each) => {
			Each.method == "as_str"
				&& matches!(
					&*Each.receiver,

					Expr::Path(Receiver)
						if Receiver
							.path
							.segments
							.last()
							.is_some_and(|Value| Value.ident == Name)
				)
		},

		_ => false,
	}
}

use syn::Expr;
