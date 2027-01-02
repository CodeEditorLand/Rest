//! # Schema::Types::Parse::Namespace_Body: walks one namespace's exported declarations for variables and functions

/// Walks one namespace's exported declarations for variables and
/// functions.
pub(crate) fn Fn(
	Body: &TSNamespaceDeclarationBody<'_>,

	Text: &str,

	Out: &mut Types,
) {
	let TSNamespaceDeclarationBody::TSModuleBlock(Block) = Body else {
		return;
	};

	for Statement in &Block.body {
		let Statement::ExportDeclaration(Export) = Statement else {
			continue;
		};

		match &Export.declaration {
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
	Parse::Variables::Fn as Variables,
	SchemaTypes as Types,
};
