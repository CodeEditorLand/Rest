//! # Fact::Upstream::EffectClaims::Forms: the `(method, kind)` pairs one `Matches` claims
//!
//! ## Contract
//!
//! - `Fn(&[Stmt]) -> Vec<(String, &'static str)>`: when the body holds an outer
//!   `match MethodName` whose arm bodies are `true`, the string literals its
//!   patterns name, in source order, as `Exact`; otherwise the predicate forms
//!   the last expression states through `ExprForms::Fn`.
//! - `MUST` keep each method once, in source order (mechanism: the `Out`
//!   duplicate check).
//! - Refuses an arm whose body is not the boolean `true` (mechanism:
//!   `continue`).
//!
//! ## Limits
//!
//! - Reads literal patterns only; a guard or binding arm is not a claim.
//! - A non-match body is read from its last statement only.

/// The `(method, kind)` pairs one `Matches` body claims, in source order.
pub fn Fn(Statements:&[Stmt]) -> Vec<(String, &'static str)> {

	match super::super::Pattern::Find::Fn(Statements) {
		Some(Value) => {
			let mut Out:Vec<(String, &'static str)> = Vec::new();

			for Arm in &Value.arms {
				let Expr::Lit(Literal) = &*Arm.body else {
					continue;
				};

				let Lit::Bool(Bool) = &Literal.lit else {
					continue;
				};

				if !Bool.value {
					continue;
				}

				for Text in super::Patterns::Fn(&Arm.pat) {
					if !Out.iter().any(|(Each, _)| *Each == Text) {
						Out.push((Text, "Exact"));
					}
				}
			}

			Out
		},

		None => {
			match Statements.last() {
				Some(Stmt::Expr(Value, _)) => super::ExprForms::Fn(Value),

				_ => Vec::new(),
			}
		},
	}
}

use syn::{Expr, Lit, Stmt};
