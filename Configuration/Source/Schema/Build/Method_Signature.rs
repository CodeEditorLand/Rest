//! # Schema::Build::Method_Signature

/// Reads one interface method signature into a structured `Method`.
pub(crate) fn Fn(
	Method:&TSMethodSignature<'_>,

	Text:&str,

	Namespace:&str,
) -> Result<Option<Method>, String> {
	let Some(Name) = Key_Name(&Method.key) else {
		return Ok(None);
	};

	Method_From(
		&Name,
		Namespace,
		&Method.params,
		Method.return_type.as_deref(),
		Text,
	)
	.map(Some)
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
	Build::Method_From::Fn as Method_From,
	Collect::Key_Name::Fn as Key_Name,
	Shape::Method::Struct as Method,
};
