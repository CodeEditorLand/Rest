//! # Schema::Build::Build_Params: builds one OXC formal parameter list from structured parameters

/// Builds one OXC formal parameter list from structured parameters.
pub(crate) fn Fn<'a>(
	Params: &[Method_Param],

	Allocator: &'a Allocator,
) -> Result<Syntactic::TypeScript::Oxc::Box<'a, FormalParameters<'a>>, String> {
	let Builder = AstBuilder::new(Allocator);

	let mut Items: Syntactic::TypeScript::Oxc::Vec<'a, FormalParameter<'a>> =
		Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

	let mut Rest: Option<
		Syntactic::TypeScript::Oxc::Box<'a, FormalParameterRest<'a>>,
	> = None;

	for Param in Params {
		let Pattern = BindingPattern::new_binding_identifier(
			SPAN,
			Allocator.alloc_str(&Param.Name),
			&Builder,
		);

		let Annotation = match Param.Type.is_empty() {
			true => None,

			false => {
				Some(TSTypeAnnotation::boxed(
					SPAN,
					Parse_Type(&Param.Type, Allocator)?,
					&Builder,
				))
			},
		};

		if Param.Rest {
			let Argument = BindingRestElement::new(SPAN, Pattern, &Builder);

			Rest = Some(FormalParameterRest::boxed(
				SPAN,
				{
					let Eliminated: Syntactic::TypeScript::Oxc::Vec<
						'a,
						Syntactic::TypeScript::Oxc::Ast::ast::Decorator<'a>,
					> = Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

					Eliminated
				},
				Argument,
				Annotation,
				&Builder,
			));

			continue;
		}

		Items.push(FormalParameter::new(
			SPAN,
			{
				let Eliminated: Syntactic::TypeScript::Oxc::Vec<
					'a,
					Syntactic::TypeScript::Oxc::Ast::ast::Decorator<'a>,
				> = Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

				Eliminated
			},
			Pattern,
			Annotation,
			None,
			Param.Optional,
			None,
			false,
			false,
			&Builder,
		));
	}

	Ok(FormalParameters::boxed(
		SPAN,
		FormalParameterKind::Signature,
		Items,
		Rest,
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
	Build::Parse_Type::Fn as Parse_Type,
	Shape::Method_Param::ShapeMethod_Param as Method_Param,
};
