//! # Schema::Build::Build_Method_Signature: builds one OXC method signature from the structured name, parameters and return type

/// Builds one OXC method signature from the structured name, parameters and
/// return type.
pub(crate) fn Fn<'a>(
	Name: &str,

	Params: &[Method_Param],

	Return: &str,

	Allocator: &'a Allocator,
) -> Result<TSSignature<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	let Key = PropertyKey::new_static_identifier(
		SPAN,
		Allocator.alloc_str(Name),
		&Builder,
	);

	let Parameters = Build_Params(Params, Allocator)?;

	let Return_Type = match Return.is_empty() {
		true => None,

		false => {
			Some(TSTypeAnnotation::boxed(
				SPAN,
				Parse_Type(Return, Allocator)?,
				&Builder,
			))
		},
	};

	Ok(TSSignature::new_ts_method_signature(
		SPAN,
		Key,
		false,
		TSMethodSignatureKind::Method,
		None,
		None,
		Parameters,
		Return_Type,
		&Builder,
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
		Codegen::{Codegen, Context, Gen},
		GetSpan,
		SPAN,
		SourceType,
	},
	Traverse::{Visit, walk},
};
use serde::{Deserialize, Serialize};

use crate::Schema::{
	Build::{Build_Params::Fn as Build_Params, Parse_Type::Fn as Parse_Type},
	Shape::Method_Param::ShapeMethod_Param as Method_Param,
};
