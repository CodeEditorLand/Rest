//! # Schema::Parse::API

/// Parse only the exported namespace functions from `vscode.d.ts`,
/// sorted by `(Namespace, Name)` with overloads in source order.
///
/// # Errors
///
/// Returns an `Err` naming the path when the file is missing or unparsable,
/// or when no `declare module 'vscode'` block exists.
pub fn Fn(VSCodeDts:&Path) -> Result<Vec<crate::Schema::API::Struct>, String> {
	let Text = R!((Hosted::File::Read::Fn(VSCodeDts)) |> Context(VSCodeDts.display()))?;

	crate::Schema::API::Parse::Fn(&Text, VSCodeDts)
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
