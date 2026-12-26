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

use oxc_allocator::Allocator;

use oxc_ast::{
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

use oxc_ast_visit::{Visit, walk};

use oxc_codegen::{Codegen, Context, Gen};

use oxc_span::{SPAN, SourceType};

use crate::Schema::{
	Fixture::Build::Type_Argument::Fn as Type_Argument,
	Shape::Model::Struct as Model,
};
