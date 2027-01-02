//! # Schema::Build::Render_Signature: renders `<Name>(<Params>): <Return>` through OXC codegen

/// Renders `<Name>(<Params>): <Return>` through OXC codegen.
pub(crate) fn Fn(
	Name: &str,

	Params: &[Method_Param],

	Return: &str,
) -> Result<String, String> {
	let Allocator = Allocator::default();

	let Signature = Build_Method_Signature(Name, Params, Return, &Allocator)?;

	Ok(Syntactic::TypeScript::Emit::Node::Fn(
		&Signature,
		Context::default().with_typescript(),
	))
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
		Codegen::Context,
		GetSpan,
		SPAN,
		SourceType,
	},
	Traverse::{Visit, walk},
};
use serde::{Deserialize, Serialize};

use crate::Schema::{
	Build::Build_Method_Signature::Fn as Build_Method_Signature,
	Shape::Method_Param::ShapeMethod_Param as Method_Param,
};
