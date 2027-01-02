//! # Schema::Fixture::Build::Type_References: the bare and qualified type reference names of one parsed program

/// The bare and qualified type reference names of one parsed program.
#[derive(Default)]
pub(crate) struct BuildType_References {
	/// Bare type names referenced anywhere in a type position.
	pub(crate) Bare: BBTreeSet<String>,

	/// Qualified type names by namespace (`vscode.DocumentSelector`).
	pub(crate) Qualified: BBTreeMap<String, BBTreeSet<String>>,
}

#[path = "Type_References/ImplVisit.rs"]
pub mod ImplVisit;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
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

use crate::Schema::Shape::Model::ShapeModelRow as Model;
