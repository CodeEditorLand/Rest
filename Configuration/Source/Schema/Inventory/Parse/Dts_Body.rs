//! # Schema::Inventory::Parse::Dts_Body

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclaration;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::VariableDeclarationKind;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use serde::Deserialize;
use serde::Serialize;

use crate::Schema::Collect::Key_Name::Fn as Key_Name;
use crate::Schema::Inventory::Parse::Namespace_Members::Fn as Namespace_Members;
use crate::Schema::Inventory::Dts::Struct as Dts;


	/// Walks the statements of `declare module 'vscode'`.
	pub(crate) fn Fn(Body:&TSModuleBlock<'_>, Out:&mut Dts) {
		for Statement in &Body.body {
			match Statement {
				Statement::ExportDeclaration(Export) => {
					match &Export.declaration {
						Declaration::TSNamespaceDeclaration(Namespace) => {
							let Name = Namespace.id.name.to_string();

							if !Name.is_empty() {
								Out.Namespaces += 1;

								Namespace_Members(Namespace, &Name, true, Out);
							}
						},

						Declaration::TSInterfaceDeclaration(_)
						| Declaration::ClassDeclaration(_)
						| Declaration::TSEnumDeclaration(_)
						| Declaration::TSTypeAliasDeclaration(_)
						| Declaration::FunctionDeclaration(_) => {
							Out.Declarations += 1;
						},

						Declaration::VariableDeclaration(Variable)
							if Variable.kind
								== VariableDeclarationKind::Const =>
						{
							Out.Declarations += 1;
						},

						_ => {},
					}
				},

				Statement::TSNamespaceDeclaration(Namespace) => {
					Namespace_Members(Namespace, "", false, Out);
				},

				_ => {},
			}
		}
	}
