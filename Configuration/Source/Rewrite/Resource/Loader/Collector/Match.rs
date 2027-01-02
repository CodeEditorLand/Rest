//! # Rewrite::Resource::Loader::Collector::Match: record the span when a node is the loader's base URL

impl<'a> LoaderCollectorRow<'a> {
	/// Record the span when the node is the loader's base URL.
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

use crate::Rewrite::Contract::{
	Outcome::ContractOutcomeEnumType as Outcome,
	Placement::ContractPlacementRow as Placement,
	Witness::Fn as Witness,
};
use super::LoaderCollectorRow;
