//! # Rewrite::Resource::Loader::Collector::Match: Match


impl<'a> Struct<'a> {
	/// Record the span when the node is the loader's base URL.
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

		match match R!(Take_Some_Or(Node.arguments.first(), Each, {
			return;
		})) {
			Argument::TemplateLiteral(Each) => {
				match Each.quasis.last() {
					Some(Each) => Each.value.raw.as_str().contains("/out/"),

					None => false,
				}
			},

			_ => false,
		} {
			true => {},

			false => {
				return;
			},
		}

		let Span = Node.span();

		self.Found = Some((Span.start as usize, Span.end as usize));
	}
}

use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use oxc_ast::ast::NewExpression;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_new_expression;
use oxc_span::GetSpan;

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Placement::Struct as Placement;
use crate::Rewrite::Contract::Witness::Fn as Witness;
use crate::Patch;
use super::Struct;
