//! # Prerequisite::ExtensionPoint::Visit::Collector::ImplVisit: collect registrations
//!
//! ## Contract
//!
//! - `Visit::visit_function`: pushes the function's name and parameters on the
//!   stack for the duration of the walk.
//! - `Visit::visit_call_expression`: records every call to a named function
//!   and every `registerExtensionPoint` registration.
//!
//! ## Limits
//!
//! - A registration argument that is not an object, identifier or literal is
//!   counted as unresolved.

use oxc_ast::ast;
use oxc_ast_visit::{Visit, walk};
use oxc_syntax::scope::ScopeFlags;

use super::Struct as Collector;
use super::super::super::super::Contract::MethodName;
use super::super::super::super::Index::Argument;
use super::super::super::super::Index::Literal;

impl<'a> Visit<'a> for Collector {
	fn visit_function(&mut self, It:&ast::Function<'a>, Flags:ScopeFlags) {
		self.Stack.push((It.id.as_ref().map(|Each| Each.name.to_string()), {
			let Eliminated:Vec<String> = It
				.params
				.items
				.iter()
				.filter_map(|Each| {
					match &Each.pattern {
						ast::BindingPattern::BindingIdentifier(Ident) => {
							Some(Ident.name.to_string())
						},

						_ => None,
					}
				})
				.collect();

			Eliminated
		}));

		walk::walk_function(self, It, Flags);

		self.Stack.pop();
	}

	fn visit_call_expression(&mut self, It:&ast::CallExpression<'a>) {
		// Every call to a named function is recorded, because a registration
		// may take its name from a parameter supplied here.
		match &It.callee {
			ast::Expression::Identifier(Callee) => {
				let Args:Vec<String> =
					It.arguments.iter().map(Argument::Fn).collect();

				self.Calls
					.entry(Callee.name.to_string())
					.or_default()
					.push(Args);
			},

			_ => {},
		}

		if match &It.callee {
			ast::Expression::StaticMemberExpression(Member) => {
				Member.property.name == MethodName::Const
			},

			_ => false,
		} {
			match It.arguments.first() {
				Some(ast::Argument::ObjectExpression(Object)) => {
					match Literal::Fn(Object) {
						Some(Each) => {
							self.Names.insert(Each);
						},

						// The descriptor is inline but its name is not a
						// literal - it may be a parameter of this function.
						None => {
							self.Descriptor(Object);
						},
					}
				},

				// A descriptor declared as a constant anywhere in the tree.
				Some(ast::Argument::Identifier(Ident)) => {
					match self.Constants.get(&Ident.name.to_string()) {
						Some(Each) => {
							self.Names.insert(Each.clone());
						},

						// Imported from outside the walked tree, or built at
						// runtime: recorded, not guessed.
						None => {
							self.Unresolved += 1;
						},
					}
				},

				Some(_) => {
					self.Unresolved += 1;
				},

				None => {},
			}
		}

		walk::walk_call_expression(self, It);
	}
}
