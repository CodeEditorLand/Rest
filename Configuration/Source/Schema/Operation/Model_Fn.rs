//! # Schema::Operation::Model_Fn

/// Parses all three VS Code sources, deriving `vscode.d.ts` from `ExtHost`,
/// and returns the model including `API`.
///
/// # Errors
///
/// Returns an `Err` under the same conditions as `Fn_With_API`.
pub fn Fn(LanguageFeatures:&Path, ExtHost:&Path) -> Result<Model, String> {
	let VSCodeDts = VSCode_Dts(ExtHost)?;

	Parse::Fn_With_API::Fn(LanguageFeatures, ExtHost, &VSCodeDts)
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
	Operation::VSCode_Dts::Fn as VSCode_Dts,
	Parse,
	Shape::Model::Struct as Model,
};
