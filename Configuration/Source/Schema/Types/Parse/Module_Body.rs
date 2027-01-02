//! # Schema::Types::Parse::Module_Body: walks the statements of `declare module 'vscode'`

/// Walks the statements of `declare module 'vscode'`.
pub(crate) fn Fn(Body: &TSModuleBlock<'_>, Text: &str, Out: &mut Types) {
	for Statement in &Body.body {
		match Statement {
			Statement::ExportDeclaration(Export) => {
				match &Export.declaration {
					Declaration::TSInterfaceDeclaration(Interface) => {
						Out.Interfaces.push(Interface.id.name.to_string());
					},

					Declaration::ClassDeclaration(Class) => {
						if let Some(ID) = &Class.id {
							Out.Classes.push(ID.name.to_string());
						}
					},

					Declaration::TSEnumDeclaration(Enum) => {
						Out.Enums.push(Enum.id.name.to_string());
					},

					Declaration::TSTypeAliasDeclaration(Alias) => {
						Out.Aliases.push(Alias.id.name.to_string());
					},

					Declaration::TSNamespaceDeclaration(Namespace) => {
						Out.Namespaces.push(Namespace.id.name.to_string());

						Namespace_Body(&Namespace.body, Text, Out);
					},

					Declaration::VariableDeclaration(Variable) => {
						Variables(Variable, Text, Out);
					},

					Declaration::FunctionDeclaration(Function) => {
						if let Some(ID) = &Function.id {
							Out.Functions.push(ID.name.to_string());
						}
					},

					_ => {},
				}
			},

			// A bare namespace contributes members but is not listed in
			// `Namespaces`; only explicitly exported namespaces enter the
			// schema type namespace list.
			Statement::TSNamespaceDeclaration(Namespace) => {
				Namespace_Body(&Namespace.body, Text, Out);
			},

			_ => {},
		}
	}
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		Declaration,
		Statement,
		TSModuleBlock,
		TSNamespaceDeclarationBody,
		TSType,
		VariableDeclaration,
		VariableDeclarationKind,
	},
};
use serde::{Deserialize, Serialize};

use crate::Schema::Types::{
	Parse::{Namespace_Body::Fn as Namespace_Body, Variables::Fn as Variables},
	SchemaTypes as Types,
};
