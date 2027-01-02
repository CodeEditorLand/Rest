//! # Schema::Fixture::Feature::Ext_Host: builds the `extHost.api.impl.ts` fixture text from `Model.Methods`

/// Builds the `extHost.api.impl.ts` fixture text from `Model.Methods`.
pub fn Fn(Model: &Model) -> Result<String, String> {
	Ok(Ext_Host_With_Prelude(Model)?.0)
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

use crate::Schema::{
	Fixture::Feature::Ext_Host_With_Prelude::Fn as Ext_Host_With_Prelude,
	Shape::Model::ShapeModelRow as Model,
};
