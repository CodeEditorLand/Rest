//! # Schema::Fixture::Build::Gate_Fixture

/// Type-checks one generated fixture through the shared tsrs gate, prefixing
/// the minimal ambient prelude for external type names.
pub(crate) fn Fn(
	Label:&str,

	Source:&str,

	Prelude:&str,

	Path:&Path,
) -> Result<(), String> {
	let Overlay = match Prelude.is_empty() {
		true => Source.to_string(),

		false => format!("{Prelude}\n{Source}"),
	};

	Syntactic::TypeScript::Validate::Gate::Fn(Label, &Overlay, Path)
}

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
