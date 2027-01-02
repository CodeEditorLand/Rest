//! # Schema::Fixture::Build::Type_Argument: extracts `T` from `LanguageFeatureRegistry<T>` by parsing the type with OXC and rendering its first type argument through OXC codegen

/// Extracts `T` from `LanguageFeatureRegistry<T>` by parsing the type with
/// OXC and rendering its first type argument through OXC codegen.
pub(crate) fn Fn(Type: &str) -> Result<Option<String>, String> {
	let Allocator = Allocator::default();

	let TSType::TSTypeReference(Reference) =
		crate::Schema::Build::Parse_Type::Fn(Type, &Allocator)?
	else {
		return Ok(None);
	};

	let TSTypeName::IdentifierReference(Name) = &Reference.type_name else {
		return Ok(None);
	};

	if Name.name.as_str() != "LanguageFeatureRegistry" {
		return Ok(None);
	}

	let Some(Arguments) = &Reference.type_arguments else {
		return Ok(None);
	};

	let Some(First) = Arguments.params.first() else {
		return Ok(None);
	};

	Ok(Some(Syntactic::TypeScript::Emit::Node::Fn(
		First,
		Context::default().with_typescript(),
	)))
}

use std::path::Path;

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::{
			ast::{
				BindingIdentifier,
				BindingPattern,
				Expression,
				Function,
				FunctionBody,
				FunctionType,
				IdentifierName,
				ObjectMethodKind,
				ObjectPropertyKind,
				Program,
				PropertyKey,
				Statement,
				TSInterfaceBody,
				TSInterfaceHeritage,
				TSSignature,
				TSType,
				TSTypeAnnotation,
				TSTypeName,
				TSTypeReference,
			},
			builder::AstBuilder,
		},
		Codegen::Context,
		SPAN,
		SourceType,
	},
	Traverse::{Visit, walk},
};

use crate::Schema::Shape::Model::ShapeModelRow as Model;
