//! # Schema::Shape::Method_Param

/// One parameter of a schema method signature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Exact parameter identifier (or pattern text for a destructured
	/// parameter).
	#[serde(default)]
	pub Name:String,

	/// Exact type text from the AST (`vscode.DocumentSelector`, `string[]`).
	#[serde(default)]
	pub Type:String,

	/// Whether the parameter can be omitted: `?` on a formal parameter, or a
	/// trailing rest parameter.
	#[serde(default)]
	pub Optional:bool,

	/// Whether the parameter is a trailing rest parameter (`...items`).
	#[serde(default)]
	pub Rest:bool,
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
