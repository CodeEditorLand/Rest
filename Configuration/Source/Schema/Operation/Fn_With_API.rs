//! # Schema::Operation::Fn_With_API

/// Parses the VS Code schema with an explicit `vscode.d.ts` path and writes
/// `<Out>/Schema.json`.
///
/// Returns the number of extracted language-feature declarations (interface
/// fields + interface methods + `languages` methods); API functions are stored
/// in `Model.API`.
///
/// # Errors
///
/// Returns an `Err` when a source file is missing or unparsable, a required
/// interface or object is missing or duplicated, or `<Out>/Schema.json` cannot
/// be written.
pub fn Fn(
	LanguageFeatures:&Path,

	ExtHost:&Path,

	VSCodeDts:&Path,

	Out:&Path,
) -> Result<usize, String> {
	let Model = Parse::Fn_With_API::Fn(LanguageFeatures, ExtHost, VSCodeDts)?;

	Fn_With_Model(&Model, Out)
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
	Operation::Fn_With_Model::Fn as Fn_With_Model,
	Parse,
	Shape::Model::Struct as Model,
};
