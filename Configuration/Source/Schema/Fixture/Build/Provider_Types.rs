//! # Schema::Fixture::Build::Provider_Types

/// Derives the unique provider type aliases from the field type arguments, in
/// field order.
pub(crate) fn Fn(Model:&Model) -> Result<Vec<String>, String> {
	let mut Types:Vec<String> = Vec::new();

	for Interface in &Model.Interfaces {
		for Field in &Interface.Fields {
			let Some(Argument) =
				Type_Argument(&Field.Type).map_err(|Error| {
					format!(
						"field `{}` type `{}`: {Error}",
						Field.Name, Field.Type
					)
				})?
			else {
				return Err(format!(
					"field `{}` type `{}` is not LanguageFeatureRegistry<T>",
					Field.Name, Field.Type
				));
			};

			if Argument.is_empty() {
				return Err(format!(
					"field `{}` type `{}` has no provider type argument",
					Field.Name, Field.Type
				));
			}

			if !Types.iter().any(|Each| Each == &Argument) {
				Types.push(Argument);
			}
		}
	}

	Ok(Types)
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
	Fixture::Build::Type_Argument::Fn as Type_Argument,
	Shape::Model::Struct as Model,
};
