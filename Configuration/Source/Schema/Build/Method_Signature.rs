//! # Schema::Build::Method_Signature: reads one interface method signature into a structured `Method`

/// Reads one interface method signature into a structured `Method`.
pub(crate) fn Fn(
	Method: &TSMethodSignature<'_>,

	Text: &str,

	Namespace: &str,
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
use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::{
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
		},
		Codegen::{Codegen, Context, Gen},
		GetSpan,
		SPAN,
		SourceType,
	},
	Traverse::{Visit, walk},
};
use serde::{Deserialize, Serialize};

use crate::Schema::{
	Build::Method_From::Fn as Method_From,
	Collect::Key_Name::Fn as Key_Name,
	Shape::Method::ShapeMethod as Method,
};
