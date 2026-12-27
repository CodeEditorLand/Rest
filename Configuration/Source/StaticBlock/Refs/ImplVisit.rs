//! # StaticBlock::Refs::ImplVisit: collect class-name references in a static block

impl<'a, 'ast> Visit<'ast> for Refs<'a> {
	fn visit_expression(&mut self, Node:&Expression<'ast>) {
		match Node {
			Expression::Identifier(Each) => {
				let Name = Each.name.as_str();

				let Resolved = Each.reference_id.get().and_then(|Each| {
					self.Scoping.get_reference(Each).symbol_id()
				});

				match Name == self.Name
					&& self.Symbol.is_some()
					&& Resolved == self.Symbol
				{
					true => {
						let Span = Each.span();

						self.Found
							.push((Span.start as usize, Span.end as usize));
					},

					false => {},
				}
			},

			_ => {},
		}

		walk_expression(self, Node);
	}

	fn visit_function(&mut self, _Node:&Function<'ast>, _Flags:ScopeFlags) {
		// A nested function has its own `this`; do not descend.
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Expression, Function};
use Syntactic::TypeScript::Traverse::{Visit, walk::walk_expression};
use Syntactic::TypeScript::Oxc::GetSpan;
use Syntactic::TypeScript::Oxc::Syntax::scope::ScopeFlags;

use super::Struct as Refs;
