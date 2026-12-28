//! # Schema::Fixture::Build::Ambient_Alias

/// One ambient type alias that accepts up to four type arguments, so a
/// prelude never shadows a generic global (`Array`, `Promise`, `Thenable`).
pub(crate) fn Fn(Name:&str) -> String {

	format!(
		"type {Name}<T = unknown, U = unknown, V = unknown, W = unknown> = \
		 unknown;"
	)
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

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

use crate::Schema::Shape::Model::Struct as Model;
