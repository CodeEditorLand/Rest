//! # Schema::Build::Parse_Type

/// Parses one type text into an OXC type node.
pub(crate) fn Fn<'a>(
	Text:&str,

	Allocator:&'a Allocator,
) -> Result<TSType<'a>, String> {
	let Stub = Allocator.alloc_str(&format!("type __Tail = {Text};"));

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(Allocator, Stub, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		return Err(format!("invalid type `{Text}`"));
	}

	for Each in Parsed.program.body {
		if let Statement::TSTypeAliasDeclaration(Decl) = Each {
			return Ok(Decl.unbox().type_annotation);
		}
	}

	Err(format!("no type parsed for `{Text}`"))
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
