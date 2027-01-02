//! # Rewrite::Resource::Worker::Workers::Match: record one construction when it names a worker entry

impl<'a> WorkerWorkers<'a> {
	/// Record one construction when it names a worker entry.
	pub(crate) fn Match(&mut self, Node: &NewExpression) {
		match match &Node.callee {
			Expression::Identifier(Each) => Each.name == "URL",

			_ => false,
		} {
			true => {},

			false => {
				return;
			},
		}

		let Relative = match Node.arguments.first() {
			Some(Argument::StringLiteral(Each)) => {
				match Each.value.as_str() {
					Some(Each) => Each.to_string(),

					None => {
						return;
					},
				}
			},

			Some(Argument::TemplateLiteral(Each)) => {
				match (Each.expressions.is_empty(), Each.quasis.len()) {
					(true, 1) => Each.quasis[0].value.raw.as_str().to_string(),

					_ => {
						return;
					},
				}
			},

			_ => {
				return;
			},
		};

		match R!(Take_Some_Or(Node.arguments.get(1), Each, {
			return;
		})) {
			Argument::ImportMeta(_) => {},

			_ => {
				return;
			},
		}

		match IsWorkerEntry(&Relative) {
			true => {},

			false => {
				return;
			},
		}

		let Span = Node.span();

		match Resolve(self.File, &Relative) {
			Some(Each) => {
				self.Found.push((
					Span.start as usize,
					Span.end as usize,
					crate::Rewrite::Shapes::Program::Worker::Worker_URL_For::Fn(
						Witness().Application,
						&Each,
					),
				))
			},

			None => {},
		}
	}
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{Argument, Expression, NewExpression},
			GetSpan,
		},
		Traverse::{Visit, walk::walk_new_expression},
	},
};

use crate::Rewrite::{
	Contract::{
		Outcome::ContractOutcomeEnumType as Outcome,
		Witness::Fn as Witness,
	},
	Resource::Worker::{
		IsWorkerEntry::Fn as IsWorkerEntry,
		Resolve::Fn as Resolve,
	},
};
use super::WorkerWorkers;
