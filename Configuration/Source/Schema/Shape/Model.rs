//! # Schema::Shape::Model

/// The derived VS Code language-feature schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Interfaces parsed from `languageFeatures.ts`.
	pub Interfaces:Vec<Interface>,

	/// `languages.register*Provider` methods parsed from
	/// `extHost.api.impl.ts`.
	pub Methods:Vec<Method>,

	/// Exported namespace functions from `vscode.d.ts`, sorted by
	/// `(Namespace, Name)` with source order preserved within overloads.
	#[serde(default, rename = "api")]
	pub API:Vec<API::Struct>,

	/// Declaration inventory from `vscode.d.ts` (interfaces, classes, enums,
	/// type aliases, events, namespaces, variables, functions).
	#[serde(default)]
	pub Types:Types::Struct,
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
	ast::{
		BindingPattern,
		BindingRestElement,
		CallExpression,
		Declaration,
		Expression,
		FormalParameter,
		FormalParameterKind,
		FormalParameterRest,
		FormalParameters,
		ObjectExpression,
		ObjectPropertyKind,
		PropertyKey,
		Statement,
		TSInterfaceDeclaration,
		TSMethodSignature,
		TSMethodSignatureKind,
		TSModuleBlock,
		TSNamespaceDeclaration,
		TSNamespaceDeclarationBody,
		TSPropertySignature,
		TSSignature,
		TSType,
		TSTypeAnnotation,
		TSTypeName,
		VariableDeclarator,
	},
	builder::AstBuilder,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::Codegen::{Codegen, Context, Gen};
use Syntactic::TypeScript::Oxc::{GetSpan, SPAN, SourceType};
use serde::{Deserialize, Serialize};

use crate::Schema::{
	API,
	Shape::{Interface::Struct as Interface, Method::Struct as Method},
	Types,
};
