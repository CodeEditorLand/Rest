//! # Fact::Upstream::EffectClaimPolicy::Expression: the predicate forms one expression states
//!
//! ## Contract
//!
//! - `Fn(&Expr) -> Vec<(String, &'static str)>`: the `(method, kind)` pairs a
//!   non-match predicate states: `MethodName == "x"` (either operand order) as
//!   `Exact`, `MethodName.starts_with("x")` as `Prefix`,
//!   `MethodName.ends_with("x")` as `Suffix`, `or`/`and` combining both sides,
//!   a parenthesised expression unwrapped, and a `match` whose arms are `true`
//!   as its pattern literals (`Exact`).
//! - Refuses any other expression with an empty list.
//!
//! ## Limits
//!
//! - Reads the four predicate shapes above only; a call to a helper predicate
//!   is not evaluated.

/// The predicate forms one expression states, when the predicate is not a
/// match.
pub fn Fn(Expression: &Expr) -> Vec<(String, &'static str)> {
	match Expression {
		Expr::Paren(Each) => Fn(&Each.expr),

		Expr::Binary(Each) => {
			match Each.op {
				BinOp::Or(_) | BinOp::And(_) => {
					let mut Forms = Fn(&Each.left);

					Forms.extend(Fn(&Each.right));

					Forms
				},

				BinOp::Eq(_) => {
					match (
						super::super::Predicate::IsMethod::Fn(
							&Each.left,
							"MethodName",
						),
						super::super::Predicate::Literal::Fn(&Each.right),
					) {
						(true, Some(Text)) => vec![(Text, "Exact")],

						_ => {
							match (
								super::super::Predicate::IsMethod::Fn(
									&Each.right,
									"MethodName",
								),
								super::super::Predicate::Literal::Fn(
									&Each.left,
								),
							) {
								(true, Some(Text)) => {
									vec![(Text, "Exact")]
								},

								_ => Vec::new(),
							}
						},
					}
				},

				_ => Vec::new(),
			}
		},

		Expr::MethodCall(Each) => {
			match (Each.method.to_string().as_str(), Each.args.first()) {
				("starts_with", Some(Value)) => {
					match super::super::Predicate::Literal::Fn(Value) {
						Some(Text) => vec![(Text, "Prefix")],

						None => Vec::new(),
					}
				},

				("ends_with", Some(Value)) => {
					match super::super::Predicate::Literal::Fn(Value) {
						Some(Text) => vec![(Text, "Suffix")],

						None => Vec::new(),
					}
				},

				_ => Vec::new(),
			}
		},

		Expr::Match(Value) => {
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

		_ => Vec::new(),
	}
}

use syn::{BinOp, Expr, Lit};
