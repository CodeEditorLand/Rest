//! # Schema::Build::Method_From: builds one structured method from its name, formal parameters, return type and source text; the signature is rendered through OXC codegen

/// Builds one structured method from its name, formal parameters, return type
/// and source text; the signature is rendered through OXC codegen.
pub(crate) fn Fn(
	Name: &str,

	Namespace: &str,

	Params: &FormalParameters<'_>,

	Return_Type: Option<&TSTypeAnnotation<'_>>,

	Text: &str,
) -> Result<Method, String> {
	let Structured = API::Params::Method_Fn::Fn(Params, Text);

	let Return = Return_Text(Return_Type, Text);

	let Signature = Render_Signature(Name, &Structured, &Return)?;

	Ok(Method {
		Name: Name.to_string(),

		Namespace: Namespace.to_string(),

		Params: Structured,

		Return,

		Signature,

		Target: Vec::new(),
	})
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
	API,
	Build::{
		Render_Signature::Fn as Render_Signature,
		Return_Text::Fn as Return_Text,
	},
	Shape::Method::ShapeMethod as Method,
};
