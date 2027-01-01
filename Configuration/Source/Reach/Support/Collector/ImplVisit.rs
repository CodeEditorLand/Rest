//! # Reach::Support::Collector::ImplVisit: collect import specifiers

impl<'a> Visit<'a> for Collector {
	fn visit_import_declaration(&mut self, It: &ImportDeclaration<'a>) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_export_all_declaration(&mut self, It: &ExportAllDeclaration<'a>) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_export_all_declaration(self, It);
	}

	fn visit_export_from_declaration(
		&mut self,

		It: &ExportFromDeclaration<'a>,
	) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_export_from_declaration(self, It);
	}

	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
		match match &It.callee {
			Expression::Identifier(Each) => Some(Each.name.as_str()),

			_ => None,
		} {
			// VS Code's AMD loader and CommonJS `require` name a package in
			// their first string argument; a package reached only through
			// either still has to be placed beside the tree.
			Some("importAMDNodeModule") | Some("require") => {
				match It.arguments.first() {
					Some(Argument::StringLiteral(One)) => {
						match One.value.as_str() {
							Some(Each) => {
								self.Out.push(Each.to_string());
							},

							None => {},
						}
					},

					_ => {},
				}
			},

			_ => {},
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_import_expression(&mut self, It: &ImportExpression<'a>) {
		match &It.source {
			Expression::StringLiteral(Each) => {
				match Each.value.as_str() {
					Some(Each) => {
						self.Out.push(Each.to_string());
					},

					None => {},
				}
			},

			_ => {},
		}

		walk::walk_import_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		Argument,
		CallExpression,
		ExportAllDeclaration,
		ExportFromDeclaration,
		Expression,
		ImportDeclaration,
		ImportExpression,
	},
	Traverse::{Visit, walk},
};

use super::SupportCollectorRow as Collector;
