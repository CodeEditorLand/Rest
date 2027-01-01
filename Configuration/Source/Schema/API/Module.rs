//! # Schema::API::Module: walk a module block for namespaces
//!
//! ## Contract
//!
//! - `Fn(<Body>, <Text>, <Out>)`: descends every exported and bare `namespace`
//!   declaration in the `declare module 'vscode'` block, delegating each to
//!   `Namespace::Fn`.
//!
//! ## Limits
//!
//! - Only namespace declarations are visited; functions, variables and other
//!   top-level statements are skipped.
//! - Pure AST walk: no errors or refusals.

/// Walks a module block and visits each namespace declaration.
pub fn Fn(Body: &TSModuleBlock<'_>, Text: &str, Out: &mut Vec<SchemaAPI>) {
	for Statement in &Body.body {
		match Statement {
			Statement::ExportDeclaration(Export) => {
				match &Export.declaration {
					Declaration::TSNamespaceDeclaration(Namespace) => {
						crate::Schema::API::Namespace::Fn(Namespace, Text, Out);
					},

					_ => {},
				}
			},

			Statement::TSNamespaceDeclaration(Namespace) => {
				crate::Schema::API::Namespace::Fn(Namespace, Text, Out);
			},

			_ => {},
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration,
	Statement,
	TSModuleBlock,
};

use crate::Schema::API::SchemaAPI;
