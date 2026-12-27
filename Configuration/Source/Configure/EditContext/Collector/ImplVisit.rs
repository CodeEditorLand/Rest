//! # Configure::EditContext::Collector::ImplVisit: collect registrations
//!
//! ## Contract
//!
//! - `Visit::visit_new_expression`: collects every `EditorBooleanOption`
//!   construction wherever it sits and records the default argument's span.
//!
//! ## Limits
//!
//! - It recognises only a `new EditorBooleanOption(...)` callee.

impl<'a, 'ast> Visit<'ast> for Collector<'a> {
	fn visit_new_expression(&mut self, Node:&NewExpression<'ast>) {
		let Named = match &Node.callee {
			Expression::Identifier(Each) => Each.name == "EditorBooleanOption",

			_ => false,
		};

		match Named {
			true => self.Argument(Node),

			false => {},
		}

		walk_new_expression(self, Node);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Expression, NewExpression};
use Syntactic::TypeScript::Traverse::{Visit, walk::walk_new_expression};

use super::Struct as Collector;
