//! # Schema::Fixture::Feature::Language_Features: builds the `languageFeatures.ts` fixture text from `Model.Interfaces`

/// Builds the `languageFeatures.ts` fixture text from `Model.Interfaces`.
///
/// # Errors
///
/// Returns an `Err` when the model has no interface or a field type is not
/// `LanguageFeatureRegistry<T>` with a type argument.
pub fn Fn(Model: &Model) -> Result<String, String> {
	Ok(Language_Features_With_Prelude(Model)?.0)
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
		Codegen::{Codegen, Context, Gen},
		SPAN,
		SourceType,
	},
	Traverse::{Visit, walk},
};

use crate::Schema::{
	Fixture::Feature::Language_Features_With_Prelude::Fn as Language_Features_With_Prelude,
	Shape::Model::ShapeModelRow as Model,
};
