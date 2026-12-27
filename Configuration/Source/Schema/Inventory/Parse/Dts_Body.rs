//! # Schema::Inventory::Parse::Dts_Body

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
						if Variable.kind == VariableDeclarationKind::Const =>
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

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
	BindingPattern,
	CallExpression,
	Declaration,
	Expression,
	Statement,
	TSModuleBlock,
	TSNamespaceDeclaration,
	TSNamespaceDeclarationBody,
	TSSignature,
	VariableDeclarationKind,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use serde::{Deserialize, Serialize};

use crate::Schema::{
	Collect::Key_Name::Fn as Key_Name,
	Inventory::{
		Dts::Struct as Dts,
		Parse::Namespace_Members::Fn as Namespace_Members,
	},
};
