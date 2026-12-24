//! # Schema::Types::Parse::Module_Body

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSType;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast::ast::VariableDeclarationKind;
use serde::Deserialize;
use serde::Serialize;
use crate::Schema::Types::Parse::Namespace_Body::Fn as Namespace_Body;
use crate::Schema::Types::Parse::Variables::Fn as Variables;
use crate::Schema::Types::Struct as Types;


	/// Walks the statements of `declare module 'vscode'`.
	pub(crate) fn Fn(Body:&TSModuleBlock<'_>, Text:&str, Out:&mut Types) {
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
				// `Namespaces` (matching the exported declaration inventory).
				Statement::TSNamespaceDeclaration(Namespace) => {
					Namespace_Body(&Namespace.body, Text, Out);
				},

				_ => {},
			}
		}
	}
