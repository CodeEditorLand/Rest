//! # Schema::Fixture::Build::Type_Argument

/// Extracts `T` from `LanguageFeatureRegistry<T>` by parsing the type with
/// OXC and rendering its first type argument through OXC codegen.
pub(crate) fn Fn(Type:&str) -> Result<Option<String>, String> {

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

	let mut Codegen = Codegen::new();

	First.print(&mut Codegen, Context::default().with_typescript());

	Ok(Some(Codegen.into_source_text()))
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

use crate::Schema::Shape::Model::Struct as Model;
