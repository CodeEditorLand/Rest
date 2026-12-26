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
