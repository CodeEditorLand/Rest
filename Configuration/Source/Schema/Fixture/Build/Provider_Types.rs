//! # Schema::Fixture::Build::Provider_Types

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::BindingIdentifier;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::Expression;
use oxc_ast::ast::Function;
use oxc_ast::ast::FunctionBody;
use oxc_ast::ast::FunctionType;
use oxc_ast::ast::IdentifierName;
use oxc_ast::ast::ObjectMethodKind;
use oxc_ast::ast::ObjectPropertyKind;
use oxc_ast::ast::Program;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSInterfaceBody;
use oxc_ast::ast::TSInterfaceHeritage;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::TSTypeReference;
use oxc_ast::builder::AstBuilder;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_codegen::Codegen;
use oxc_codegen::Context;
use oxc_codegen::Gen;
use oxc_span::SPAN;
use oxc_span::SourceType;

use crate::Schema::Shape::Model::Struct as Model;
use crate::Schema::Fixture::Build::Type_Argument::Fn as Type_Argument;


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
