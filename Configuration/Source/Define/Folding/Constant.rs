//! # Define::Folding::Constant: evaluate an expression to a constant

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

			match Each.operator {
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

				UnaryOperator::Void => Some(Const::Undefined),

				_ => None,
			}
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

			match Each.operator {
				BinaryOperator::StrictEquality | BinaryOperator::Equality => {
					Some(Const::Bool(Left.Equal(&Right)))
				},

				BinaryOperator::StrictInequality
				| BinaryOperator::Inequality => Some(Const::Bool(!Left.Equal(&Right))),

				BinaryOperator::Addition => {
					match (&Left, &Right) {
						(Const::Text(A), Const::Text(B)) => {
							Some(Const::Text(format!("{A}{B}")))
						},

						(Const::Number(A), Const::Number(B)) => {
							Some(Const::Number(A + B))
						},

						_ => None,
					}
				},

				BinaryOperator::Subtraction => {
					match (Left, Right) {
						(Const::Number(A), Const::Number(B)) => {
							Some(Const::Number(A - B))
						},

						_ => None,
					}
				},

				BinaryOperator::LessThan => {
					match (Left, Right) {
						(Const::Number(A), Const::Number(B)) => {
							Some(Const::Bool(A < B))
						},

						_ => None,
					}
				},

				_ => None,
			}
		},

		_ => None,
	}
}

use oxc_ast::ast::Expression;

use oxc_syntax::operator::{BinaryOperator, LogicalOperator, UnaryOperator};

use super::Const::Enum as Const;
