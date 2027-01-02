//! # Schema::Inventory::Parse::Dts_Body: walks the statements of `declare module 'vscode'`

/// Walks the statements of `declare module 'vscode'`.
pub(crate) fn Fn(Body: &TSModuleBlock<'_>, Text: &str, Out: &mut Dts) {
	for Statement in &Body.body {
		match Statement {
			Statement::ExportDeclaration(Export) => {
				match &Export.declaration {
					Declaration::TSNamespaceDeclaration(Namespace) => {
						Walk_Namespace(Namespace, Text, Out);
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
				Walk_Namespace(Namespace, Text, Out);
			},

			_ => {},
		}
	}
}

/// Counts one top-level namespace and walks its exported members. A bare
/// `namespace` inside `declare module 'vscode'` is an ambient export, so it
/// contributes a namespace and typed member rows like an `export namespace`.
fn Walk_Namespace(
	Namespace: &TSNamespaceDeclaration<'_>,

	Text: &str,

	Out: &mut Dts,
) {
	let Name = Namespace.id.name.to_string();

	if Name.is_empty() {
		return;
	}

	Out.Namespaces += 1;

	Namespace_Members(Namespace, &Name, true, Text, Out);
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{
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
		},
	},
	Traverse::{Visit, walk},
};
use serde::{Deserialize, Serialize};

use crate::Schema::{
	Collect::Key_Name::Fn as Key_Name,
	Inventory::{
		Dts::InventoryDts as Dts,
		Parse::Namespace_Members::Fn as Namespace_Members,
	},
};
