//! # Schema::Fixture::Build::Type_References::ImplVisit: Visit for Struct

impl<'a> Visit<'a> for Struct {

	fn visit_ts_type_reference(&mut self, It:&TSTypeReference<'a>) {
		match &It.type_name {
			TSTypeName::IdentifierReference(Name) => {
				self.Bare.insert(Name.name.to_string());
			},

			TSTypeName::QualifiedName(Qualified) => {
				if let TSTypeName::IdentifierReference(Left) = &Qualified.left {
					self.Qualified
						.entry(Left.name.to_string())
						.or_default()
						.insert(Qualified.right.name.to_string());
				}
			},

			_ => {},
		}

		walk::walk_ts_type_reference(self, It);
	}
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

use super::Struct;
