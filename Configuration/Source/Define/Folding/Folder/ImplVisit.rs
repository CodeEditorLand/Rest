//! # Define::Folding::Folder::ImplVisit: fold constant-tested branches and expressions

impl<'a> Visit<'a> for Folder<'_> {
	fn visit_if_statement(&mut self, It:&IfStatement<'a>) {
		if let Some(Value) = Constant(&It.test) {
			let Replacement = match match Value.Truthy() {
				true => Some(&It.consequent),

				false => It.alternate.as_ref(),
			} {
				Some(Stmt) => {
					let Span = Stmt.span();

					self.Text[Span.start as usize..Span.end as usize]
						.to_string()
				},

				// An `if` in single-statement position (`else if (false) ...`)
				// needs a statement; an empty statement is valid everywhere a
				// statement is, unlike an empty string.
				None => String::from(";"),
			};

			let Start = It.span.start as usize;

			self.Edits.push(Edit(
				self.Text,
				Start,
				It.span.end as usize,
				Replacement,
			));

			return;
		}

		walk::walk_if_statement(self, It);
	}

	fn visit_conditional_expression(&mut self, It:&ConditionalExpression<'a>) {
		if let Some(Value) = Constant(&It.test) {
			let Chosen = match Value.Truthy() {
				true => &It.consequent,

				false => &It.alternate,
			};

			let Span = Chosen.span();

			let Replacement =
				self.Text[Span.start as usize..Span.end as usize].to_string();

			let Start = It.span.start as usize;

			self.Edits.push(Edit(
				self.Text,
				Start,
				It.span.end as usize,
				Replacement,
			));

			return;
		}

		walk::walk_conditional_expression(self, It);
	}

	fn visit_logical_expression(&mut self, It:&LogicalExpression<'a>) {
		if let Some(Left) = Constant(&It.left) {
			let Picked = match It.operator {
				LogicalOperator::Or => {
					match Left.Truthy() {
						true => Some(&It.left),

						false => Some(&It.right),
					}
				},

				LogicalOperator::And => {
					match Left.Truthy() {
						true => Some(&It.right),

						false => Some(&It.left),
					}
				},

				LogicalOperator::Coalesce => {
					match matches!(Left, Const::Null | Const::Undefined) {
						true => Some(&It.right),

						false => Some(&It.left),
					}
				},
			};

			if let Some(Picked) = Picked {
				let Span = Picked.span();

				let Replacement = self.Text
					[Span.start as usize..Span.end as usize]
					.to_string();

				let Start = It.span.start as usize;

				self.Edits.push(Edit(
					self.Text,
					Start,
					It.span.end as usize,
					Replacement,
				));

				return;
			}
		}

		walk::walk_logical_expression(self, It);
	}

	fn visit_unary_expression(&mut self, It:&UnaryExpression<'a>) {
		if let Some(Argument) = Constant(&It.argument) {
			if let Some(Value) = Unary(It.operator, Argument) {
				let Start = It.span.start as usize;

				self.Edits.push(Edit(
					self.Text,
					Start,
					It.span.end as usize,
					Value.Text(),
				));

				return;
			}
		}

		walk::walk_unary_expression(self, It);
	}

	fn visit_binary_expression(&mut self, It:&BinaryExpression<'a>) {
		if let (Some(Left), Some(Right)) =
			(Constant(&It.left), Constant(&It.right))
		{
			let Folded = Binary(It.operator, &Left, &Right);

			if let Some(Value) = Folded {
				let Start = It.span.start as usize;

				self.Edits.push(Edit(
					self.Text,
					Start,
					It.span.end as usize,
					Value.Text(),
				));

				return;
			}
		}

		walk::walk_binary_expression(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	BinaryExpression,
	ConditionalExpression,
	IfStatement,
	LogicalExpression,
	UnaryExpression,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::GetSpan;
use Syntactic::TypeScript::Oxc::Syntax::operator::LogicalOperator;

use crate::Define::Rewriting::Edit::Fn as Edit;
use super::{
	super::{
		Const::Enum as Const,
		Constant::{Binary, Fn as Constant, Unary},
	},
	Struct as Folder,
};
