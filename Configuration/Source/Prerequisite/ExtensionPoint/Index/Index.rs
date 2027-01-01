//! # Prerequisite::ExtensionPoint::Index::Index: record descriptor constants
//!
//! ## Contract
//!
//! - `Fn(<Program>, <Constants>)`: records every constant whose object literal
//!   names an extension point, by the name it is declared under.
//!
//! ## Limits
//!
//! - Only top-level variable declarations and exported variable declarations
//!   are read.

/// Record every constant whose object literal names an extension point.
pub(crate) fn Fn(
	Program: &ast::Program<'_>,

	Constants: &mut Vec<(String, String)>,
) {
	for Each in &Program.body {
		let Declaration = match Each {
			ast::Statement::VariableDeclaration(Decl) => Some(&**Decl),

			// 0.162 split the two: `export const x = ...` is an
			// `ExportDeclaration`, and `ExportNamedDeclaration` holds only
			// specifiers (`export { x }`). Matching the old shape would have
			// silently skipped every exported descriptor.
			ast::Statement::ExportDeclaration(Export) => {
				match &Export.declaration {
					ast::Declaration::VariableDeclaration(Decl) => {
						Some(&**Decl)
					},

					_ => None,
				}
			},

			_ => None,
		};

		let Declaration = R!(Take_Some_Or(Declaration, Each, continue));

		for Each in &Declaration.declarations {
			let Name = match &Each.id {
				ast::BindingPattern::BindingIdentifier(Ident) => {
					Ident.name.to_string()
				},

				_ => continue,
			};

			let Object = match &Each.init {
				Some(ast::Expression::ObjectExpression(Object)) => Object,

				_ => continue,
			};

			match Literal::Fn(Object) {
				Some(Value) => {
					Constants.push((Name, Value));
				},

				None => {},
			}
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use super::Literal;
