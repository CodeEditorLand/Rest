//! # Schema::Fixture::Text::Without_Field: returns a copy of `Model` with every interface field named `Name` removed

/// Returns a copy of `Model` with every interface field named `Name` removed.
pub fn Fn(Model: &Model, Name: &str) -> Model {
	let mut Filtered = Model.clone();

	for Interface in &mut Filtered.Interfaces {
		Interface.Fields.retain(|Field| Field.Name != Name);
	}

	Filtered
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

use crate::Schema::Shape::Model::ShapeModelRow as Model;
