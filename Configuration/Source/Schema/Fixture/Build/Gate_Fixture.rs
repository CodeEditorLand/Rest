//! # Schema::Fixture::Build::Gate_Fixture: type-checks one generated fixture through the shared tsrs gate, prefixing the minimal ambient prelude for external type names

/// Type-checks one generated fixture through the shared tsrs gate, prefixing
/// the minimal ambient prelude for external type names.
pub(crate) fn Fn(
	Label: &str,

	Source: &str,

	Prelude: &str,

	Path: &Path,
) -> Result<(), String> {
	let Overlay = match Prelude.is_empty() {
		true => Source.to_string(),

		false => format!("{Prelude}\n{Source}"),
	};

	Syntactic::TypeScript::Validate::Gate::Fn(Label, &Overlay, Path)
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
