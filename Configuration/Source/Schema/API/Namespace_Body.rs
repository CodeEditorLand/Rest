//! # Schema::API::Namespace_Body: namespace body walk
//!
//! ## Contract
//!
//! - `Fn(<Namespace>, <Body>, <Text>, <Out>)`: walks a namespace body, adding
//!   each exported function declaration through `Add::Fn` and descending nested
//!   namespaces with dotted names (`<Namespace>.<Nested>`).
//!
//! ## Limits
//!
//! - Non-exported functions and exported non-function declarations are skipped.
//! - Pure AST walk: no errors or refusals.

/// Walks a namespace body and adds each exported function.
pub fn Fn(
	Namespace:&str,

	Body:&TSNamespaceDeclarationBody<'_>,

	Text:&str,

	Out:&mut Vec<SchemaAPI>,
) {

	match Body {
		TSNamespaceDeclarationBody::TSModuleBlock(Block) => {
			for Statement in &Block.body {
				if let Statement::ExportDeclaration(Export) = Statement {
					if let Declaration::FunctionDeclaration(Function) =
						&Export.declaration
					{
						crate::Schema::API::Add::Fn(
							Namespace, Function, Text, Out,
						);
					}
				}
			}
		},

		TSNamespaceDeclarationBody::TSNamespaceDeclaration(Nested) => {
			crate::Schema::API::Namespace_Body::Fn(
				&format!("{Namespace}.{}", Nested.id.name),

				&Nested.body,

				Text,

				Out,
			);
		},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration,
	Statement,
	TSNamespaceDeclarationBody,
};

use crate::Schema::API::SchemaAPI;
