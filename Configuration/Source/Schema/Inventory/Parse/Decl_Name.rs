//! # Schema::Inventory::Parse::Decl_Name: reads the declared name of an exported namespace member

/// Reads the declared name of an exported namespace member.
pub(crate) fn Fn(Declaration: &Declaration<'_>) -> Option<String> {
	match Declaration {
		Declaration::FunctionDeclaration(Function) => {
			Function.id.as_ref().map(|ID| ID.name.to_string())
		},

		Declaration::ClassDeclaration(Class) => {
			Some(Class.id.as_ref()?.name.to_string())
		},

		Declaration::TSInterfaceDeclaration(Interface) => {
			Some(Interface.id.name.to_string())
		},

		Declaration::TSEnumDeclaration(Enum) => Some(Enum.id.name.to_string()),

		Declaration::TSTypeAliasDeclaration(Type) => {
			Some(Type.id.name.to_string())
		},

		Declaration::TSNamespaceDeclaration(Namespace) => {
			Some(Namespace.id.name.to_string())
		},

		Declaration::VariableDeclaration(Variable) => {
			let First = Variable.declarations.first()?;

			match &First.id {
				BindingPattern::BindingIdentifier(ID) => {
					Some(ID.name.to_string())
				},

				_ => None,
			}
		},

		_ => None,
	}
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

use crate::Schema::Collect::Key_Name::Fn as Key_Name;
