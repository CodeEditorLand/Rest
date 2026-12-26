//! # Schema::Fixture::Build::Type_References

/// The bare and qualified type reference names of one parsed program.
#[derive(Default)]
pub(crate) struct Struct {

	/// Bare type names referenced anywhere in a type position.
	pub(crate) Bare:BTreeSet<String>,

	/// Qualified type names by namespace (`vscode.DocumentSelector`).
	pub(crate) Qualified:BTreeMap<String, BTreeSet<String>>,
}

#[path = "Type_References/ImplVisit.rs"]
pub mod ImplVisit;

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
