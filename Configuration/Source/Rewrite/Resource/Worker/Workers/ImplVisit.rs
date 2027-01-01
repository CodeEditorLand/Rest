//! # Rewrite::Resource::Worker::Workers::ImplVisit: Visit for Struct

impl<'a, 'ast> Visit<'ast> for WorkerWorkers<'a> {
	fn visit_new_expression(&mut self, Node: &NewExpression<'ast>) {
		self.Match(Node);

		walk_new_expression(self, Node);
	}

	fn visit_call_expression(&mut self, Node: &CallExpression<'ast>) {
		self.Match_Call(Node);

		walk_call_expression(self, Node);
	}

	fn visit_variable_declarator(&mut self, Node: &VariableDeclarator<'ast>) {
		if let BindingPattern::BindingIdentifier(Ident) = &Node.id {
			if let Some(Value) = match &Node.init {
				Some(Expression::StringLiteral(Each)) => {
					Each.value.as_str().map(str::to_string)
				},

				Some(Expression::TemplateLiteral(Each)) => {
					match (Each.expressions.is_empty(), Each.quasis.len()) {
						(true, 1) => {
							Some(Each.quasis[0].value.raw.as_str().to_string())
						},

						_ => None,
					}
				},

				_ => None,
			} {
				self.Consts.insert(Ident.name.to_string(), Value);
			}
		}

		walk_variable_declarator(self, Node);
	}
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{
				Argument,
				BindingPattern,
				CallExpression,
				Expression,
				NewExpression,
				VariableDeclarator,
			},
			GetSpan,
		},
		Traverse::{
			Visit,
			walk::{
				walk_call_expression,
				walk_new_expression,
				walk_variable_declarator,
			},
		},
	},
};

use crate::Rewrite::Contract::{
	Outcome::ContractOutcomeEnumType as Outcome,
	Witness::Fn as Witness,
};
use super::WorkerWorkers;
