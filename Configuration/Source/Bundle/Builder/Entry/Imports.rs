//! # Bundle::Builder::Entry::Imports: every module specifier in one entry
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Path>) -> Vec<String>`: every static `import`, `export ...
//!   from`, literal dynamic `import()` and literal `require()`/
//!   `importAMDNodeModule()` specifier in one entry, in source order, collected
//!   by walking the OXC AST.
//! - `MUST` see a specifier across lines, with single or double quotes and in
//!   side-effect imports (mechanism: OXC parser and `Visit`).
//!
//! ## Limits
//!
//! - A computed specifier is not seen.
//! - Parse diagnostics are ignored; the statements the parser recovered are
//!   still walked.

/// Every module specifier in one entry, in source order.
pub(in crate::Bundle::Builder) fn Fn(Text:&str, Source:&Path) -> Vec<String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		&Source.to_string_lossy(),
	);

	let mut Collector = Collector { Out:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	Collector.Out
}

/// The specifiers one walk found.
struct Collector {
	/// The specifiers in source order.
	Out:Vec<String>,
}

impl<'a> Visit<'a> for Collector {
	fn visit_import_declaration(&mut self, It:&ImportDeclaration<'a>) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_export_all_declaration(&mut self, It:&ExportAllDeclaration<'a>) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_export_all_declaration(self, It);
	}

	fn visit_export_from_declaration(&mut self, It:&ExportFromDeclaration<'a>) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_export_from_declaration(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match match &It.callee {
			Expression::Identifier(Each) => Some(Each.name.as_str()),

			_ => None,
		} {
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

	fn visit_import_expression(&mut self, It:&ImportExpression<'a>) {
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

use std::path::Path;

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	CallExpression,
	ExportAllDeclaration,
	ExportFromDeclaration,
	Expression,
	ImportDeclaration,
	ImportExpression,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
