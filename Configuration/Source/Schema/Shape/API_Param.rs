//! # Schema::Shape::API_Param

/// One parameter of an exported VS Code API function.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Exact parameter identifier (or pattern text for a destructured
	/// parameter).
	pub Name:String,

	/// Exact type text from the AST (`string`, `MessageOptions`, `T[]`).
	pub Type:String,

	/// Whether the parameter can be omitted: `?` on a formal parameter, or a
	/// rest parameter (`...items: T[]`).
	pub Optional:bool,
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use oxc_allocator::Allocator;

use oxc_ast::{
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

use oxc_ast_visit::{Visit, walk};

use oxc_codegen::{Codegen, Context, Gen};

use oxc_span::{GetSpan, SPAN, SourceType};

use serde::{Deserialize, Serialize};
