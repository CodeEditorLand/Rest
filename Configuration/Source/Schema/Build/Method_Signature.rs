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

use crate::Schema::{
	Build::Method_From::Fn as Method_From,
	Collect::Key_Name::Fn as Key_Name,
	Shape::Method::Struct as Method,
};
