//! # Rewrite::Resource::Worker::Workers::Match: Match

use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use oxc_ast::ast::NewExpression;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_new_expression;
use oxc_span::GetSpan;

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Witness::Fn as Witness;
use crate::Patch;
use crate::Rewrite::Resource::Worker::IsWorkerEntry::Fn as IsWorkerEntry;
use crate::Rewrite::Resource::Worker::Resolve::Fn as Resolve;
use super::Struct;


impl<'a> Struct<'a> {
	/// Record one construction when it names a worker entry.
	pub(crate) fn Match(&mut self, Node:&NewExpression) {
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

		let Second = R!(Take_Some_Or(Node.arguments.get(1), Each, {
			return;
		}));

		match (match self
			.Text
			.get(Second.span().start as usize..Second.span().end as usize)
		{
			Some(Each) => Each.trim(),

			None => {
				return;
			},
		}) == "import.meta.url"
		{
			true => {},

			false => {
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
