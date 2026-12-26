//! # Define::Folding::Constant: evaluate an expression to a constant
//!
//! ## Contract
//!
//! - `Fn(<Expression>) -> Option<Const>`: evaluates an expression whose every
//!   operand is a constant literal, a unary operator on one, a short-circuiting
//!   logical operator on one, or a binary operator on two.
//! - `Unary(<Operator>, <Const>) -> Option<Const>` and `Binary(<Operator>,
//!   <Const>, <Const>) -> Option<Const>`: the shared operator tables used both
//!   for nested evaluation and for the folder's own rewrites.
//! - `MUST` match JavaScript semantics for the folded subset: strict equality
//!   across kinds is `false`, loose equality is folded only for same-kind
//!   operands or the `null`/`undefined` pair, numeric arithmetic only yields
//!   finite results, string relational comparison uses UTF-16 code units, and
//!   bitwise operators apply JavaScript `ToInt32`/shift-count masking.
//! - `MUST` refuse what it cannot prove: mixed string/number addition,
//!   `in`/`instanceof`, `delete`, and any non-finite arithmetic result return
//!   `None` so the original expression stays as written.
//!
//! ## Limits
//!
//! - Only literal operands are folded; a runtime value or an identifier other
//!   than `undefined` is not a constant.
//! - Template literals, calls, member reads and `ToNumber` coercions of
//!   strings/booleans are not folded.
//! - `typeof` folds to its JavaScript type name for the five constant kinds; it
//!   does not fold `typeof` of a runtime value.

/// Evaluate an expression to a constant, when every operand is one.
pub(in crate::Define) fn Fn(Expr:&Expression<'_>) -> Option<Const> {
	match Expr {
		Expression::BooleanLiteral(Each) => Some(Const::Bool(Each.value)),

		Expression::NumericLiteral(Each) => Some(Const::Number(Each.value)),

		Expression::StringLiteral(Each) => {
			Some(Const::Text(Each.value.as_str()?.to_string()))
		},

		Expression::NullLiteral(_) => Some(Const::Null),

		Expression::Identifier(Each) => {
			match Each.name.as_str() == "undefined"
				&& Each.reference_id.get().is_some()
			{
				true => Some(Const::Undefined),

				false => None,
			}
		},

		Expression::UnaryExpression(Each) => {
			let Value = Fn(&Each.argument)?;

			Unary(Each.operator, Value)
		},

		Expression::LogicalExpression(Each) => {
			let Left = Fn(&Each.left)?;

			match Each.operator {
				LogicalOperator::Or => {
					match Left.Truthy() {
						true => Some(Left),

						false => Fn(&Each.right),
					}
				},

				LogicalOperator::And => {
					match Left.Truthy() {
						true => Fn(&Each.right),

						false => Some(Left),
					}
				},

				LogicalOperator::Coalesce => {
					match matches!(Left, Const::Null | Const::Undefined) {
						true => Fn(&Each.right),

						false => Some(Left),
					}
				},
			}
		},

		Expression::BinaryExpression(Each) => {
			let Left = Fn(&Each.left)?;

			let Right = Fn(&Each.right)?;

			Binary(Each.operator, &Left, &Right)
		},

		_ => None,
	}
}

/// Evaluate one unary operator on a constant operand.
pub(in crate::Define) fn Unary(
	Operator:UnaryOperator,

	Value:Const,
) -> Option<Const> {
	match Operator {
		UnaryOperator::LogicalNot => Some(Const::Bool(!Value.Truthy())),

		UnaryOperator::UnaryNegation => {
			match Value {
				Const::Number(Each) => Some(Const::Number(-Each)),

				_ => None,
			}
		},

		UnaryOperator::UnaryPlus => {
			match Value {
				Const::Number(_) => Some(Value),

				_ => None,
			}
		},

		UnaryOperator::BitwiseNot => {
			match Value {
				Const::Number(Each) => {
					Some(Const::Number(f64::from(!To_Int32(Each))))
				},

				_ => None,
			}
		},

		UnaryOperator::Typeof => {
			Some(Const::Text(
				match Value {
					Const::Bool(_) => "boolean",

					Const::Number(_) => "number",

					Const::Text(_) => "string",

					Const::Null => "object",

					Const::Undefined => "undefined",
				}
				.to_string(),
			))
		},

		UnaryOperator::Void => Some(Const::Undefined),

		UnaryOperator::Delete => None,
	}
}

/// Evaluate one binary operator on two constant operands.
pub(in crate::Define) fn Binary(
	Operator:BinaryOperator,

	Left:&Const,

	Right:&Const,
) -> Option<Const> {
	match Operator {
		BinaryOperator::StrictEquality => Some(Const::Bool(Left.Equal(Right))),

		BinaryOperator::StrictInequality => {
			Some(Const::Bool(!Left.Equal(Right)))
		},

		BinaryOperator::Equality => Loose(Left, Right),

		BinaryOperator::Inequality => {
			Loose(Left, Right).map(|Each| Const::Bool(!Each.Truthy()))
		},

		BinaryOperator::Addition => {
			match (Left, Right) {
				(Const::Text(A), Const::Text(B)) => {
					Some(Const::Text(format!("{A}{B}")))
				},

				(Const::Number(A), Const::Number(B)) => {
					let Sum = A + B;

					match Sum.is_finite() {
						true => Some(Const::Number(Sum)),

						false => None,
					}
				},

				_ => None,
			}
		},

		BinaryOperator::Subtraction => Number(Left, Right, |A, B| A - B),

		BinaryOperator::Multiplication => Number(Left, Right, |A, B| A * B),

		BinaryOperator::Division => Number(Left, Right, |A, B| A / B),

		BinaryOperator::Remainder => Number(Left, Right, |A, B| A % B),

		BinaryOperator::Exponential => Number(Left, Right, f64::powf),

		BinaryOperator::LessThan
		| BinaryOperator::LessEqualThan
		| BinaryOperator::GreaterThan
		| BinaryOperator::GreaterEqualThan => {
			let Ordering = match (Left, Right) {
				(Const::Number(A), Const::Number(B)) => A.partial_cmp(B),

				(Const::Text(A), Const::Text(B)) => {
					Some(A.encode_utf16().cmp(B.encode_utf16()))
				},

				_ => None,
			}?;

			Some(Const::Bool(match Operator {
				BinaryOperator::LessThan => {
					Ordering == std::cmp::Ordering::Less
				},

				BinaryOperator::LessEqualThan => {
					Ordering != std::cmp::Ordering::Greater
				},

				BinaryOperator::GreaterThan => {
					Ordering == std::cmp::Ordering::Greater
				},

				BinaryOperator::GreaterEqualThan => {
					Ordering != std::cmp::Ordering::Less
				},

				_ => return None,
			}))
		},

		BinaryOperator::BitwiseAnd
		| BinaryOperator::BitwiseOR
		| BinaryOperator::BitwiseXOR
		| BinaryOperator::ShiftLeft
		| BinaryOperator::ShiftRight
		| BinaryOperator::ShiftRightZeroFill => {
			let (Const::Number(A), Const::Number(B)) = (Left, Right) else {
				return None;
			};

			let A = To_Int32(*A);

			let B = To_Int32(*B);

			let Shift = (B as u32) & 31;

			let Result = match Operator {
				BinaryOperator::BitwiseAnd => A & B,

				BinaryOperator::BitwiseOR => A | B,

				BinaryOperator::BitwiseXOR => A ^ B,

				BinaryOperator::ShiftLeft => A.wrapping_shl(Shift),

				BinaryOperator::ShiftRight => A.wrapping_shr(Shift),

				BinaryOperator::ShiftRightZeroFill => {
					return Some(Const::Number(f64::from(
						(A as u32).wrapping_shr(Shift),
					)));
				},

				_ => return None,
			};

			Some(Const::Number(f64::from(Result)))
		},

		_ => None,
	}
}

/// Apply one numeric arithmetic operator, refusing a non-finite result.
fn Number(
	Left:&Const,

	Right:&Const,

	Operator:impl FnOnce(f64, f64) -> f64,
) -> Option<Const> {
	let (Const::Number(A), Const::Number(B)) = (Left, Right) else {
		return None;
	};

	let Result = Operator(*A, *B);

	match Result.is_finite() {
		true => Some(Const::Number(Result)),

		false => None,
	}
}

/// JavaScript abstract equality for the cases that can be proven from
/// constant kinds alone; cross-kind coercions other than `null == undefined`
/// are left unfolded.
fn Loose(Left:&Const, Right:&Const) -> Option<Const> {
	match (Left, Right) {
		(Const::Null, Const::Undefined) | (Const::Undefined, Const::Null) => {
			Some(Const::Bool(true))
		},

		(Const::Bool(_), Const::Bool(_))
		| (Const::Number(_), Const::Number(_))
		| (Const::Text(_), Const::Text(_))
		| (Const::Null, Const::Null)
		| (Const::Undefined, Const::Undefined) => {
			Some(Const::Bool(Left.Equal(Right)))
		},

		_ => None,
	}
}

/// JavaScript `ToInt32`: truncate toward zero, wrap modulo 2^32 and reinterpret
/// as a signed 32-bit integer.
fn To_Int32(Value:f64) -> i32 {
	if !Value.is_finite() || Value == 0.0 {
		return 0;
	}

	let Truncated = Value.trunc();

	let Modulo = Truncated % 4_294_967_296.0;

	let Modulo = match Modulo < 0.0 {
		true => Modulo + 4_294_967_296.0,

		false => Modulo,
	};

	(Modulo as u32) as i32
}

use oxc_ast::ast::Expression;
use oxc_syntax::operator::{BinaryOperator, LogicalOperator, UnaryOperator};

use super::Const::Enum as Const;

#[cfg(test)]
mod Tests;
