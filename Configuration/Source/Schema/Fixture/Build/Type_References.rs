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

use crate::Schema::Shape::Model::Struct as Model;
