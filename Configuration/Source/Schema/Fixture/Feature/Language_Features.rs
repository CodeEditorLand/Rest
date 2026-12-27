//! # Schema::Fixture::Feature::Language_Features

/// Builds the `languageFeatures.ts` fixture text from `Model.Interfaces`.
///
/// # Errors
///
/// Returns an `Err` when the model has no interface or a field type is not
/// `LanguageFeatureRegistry<T>` with a type argument.
pub fn Fn(Model:&Model) -> Result<String, String> {
	Ok(Language_Features_With_Prelude(Model)?.0)
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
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
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::Codegen::{Codegen, Context, Gen};
use Syntactic::TypeScript::Oxc::{SPAN, SourceType};

use crate::Schema::{
	Fixture::Feature::Language_Features_With_Prelude::Fn as Language_Features_With_Prelude,
	Shape::Model::Struct as Model,
};
