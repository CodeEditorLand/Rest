//! # Fact::Upstream::EffectClaimPolicy::Forms: the `(method, kind)` pairs one `Matches` claims
//!
//! ## Contract
//!
//! - `Fn(&[Stmt]) -> Vec<(String, &'static str)>`: when the body holds an outer
//!   `match MethodName` whose arm bodies are `true`, the string literals its
//!   patterns name, in source order, as `Exact`; otherwise the predicate forms
//!   the last expression states through `Expression::Fn`.
//! - `MUST` keep each method once, in source order.
//! - Refuses an arm whose body is not the boolean `true`; a delegated predicate
//!   has no literal form and yields an empty list.
//!
//! ## Limits
//!
//! - Reads literal patterns only; a guard or binding arm is not a claim. A
//!   non-match body is read from its last statement only.

/// The `(method, kind)` pairs one `Matches` body claims, in source order.
pub fn Fn(Statements: &[Stmt]) -> Vec<(String, &'static str)> {
	match super::super::Predicate::Find::Fn(Statements) {
		Some(Value) => {
			let mut Out: Vec<(String, &'static str)> = Vec::new();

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

				for Text in super::Pattern::Fn(&Arm.pat) {
					if !Out.iter().any(|(Each, _)| *Each == Text) {
						Out.push((Text, "Exact"));
					}
				}
			}

			Out
		},

		None => {
			match Statements.last() {
				Some(Stmt::Expr(Value, _)) => super::Expression::Fn(Value),

				_ => Vec::new(),
			}
		},
	}
}

use syn::{Expr, Lit, Stmt};
