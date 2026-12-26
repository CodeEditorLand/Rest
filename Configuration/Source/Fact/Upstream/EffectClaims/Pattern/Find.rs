//! # Fact::Upstream::EffectClaims::Find: the outer `match MethodName` of a block
//!
//! ## Contract
//!
//! - `Fn(&[Stmt]) -> Option<&ExprMatch>`: the first statement-level `match`
//!   whose scrutinee is the binding `MethodName`.
//! - Refuses a block without such a match with `None` (mechanism: loop
//!   fallthrough).
//!
//! ## Limits
//!
//! - Reads statement-level matches only; a match nested in an expression is not
//!   found.
//! - The first match wins.

/// The outer `match MethodName` of one block.
pub fn Fn<'a>(Statements:&'a [Stmt]) -> Option<&'a syn::ExprMatch> {

	for Each in Statements {
		if let Stmt::Expr(Expr::Match(Value), _) = Each {
			if super::IsMethod::Fn(&Value.expr, "MethodName") {
				return Some(Value);
			}
		}
	}

	None
}

use syn::{Expr, Stmt};
