//! # Schema::Protocol::Parse::Parse: parses `extHost.protocol.ts` into the protocol model

/// Parses `extHost.protocol.ts` into the protocol model.
///
/// # Errors
///
/// Returns an `Err` naming the file and diagnostics when the source does not
/// parse, when `MainContext` proxy identifiers are absent, or when a channel's
/// shape interface is missing.
pub fn Fn(Text: &str, Path: &std::path::Path) -> Result<Protocol, String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		&Path.to_string_lossy(),
	);

	if !Parsed.diagnostics.is_empty() {
		let Errors: Vec<String> =
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return Err(format!(
			"{}: parse errors: {}",
			Path.display(),
			Errors.join("; ")
		));
	}

	Parse_Program(&Parsed.program, Text, Path)
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{
			Argument,
			BindingPattern,
			CallExpression,
			Expression,
			FormalParameter,
			ObjectExpression,
			ObjectPropertyKind,
			PropertyKey,
			TSConditionalType,
			TSFunctionType,
			TSInterfaceDeclaration,
			TSIntersectionType,
			TSMethodSignature,
			TSSignature,
			TSTupleElement,
			TSType,
			TSTypeAnnotation,
			TSTypeName,
			TSTypeReference,
			TSUnionType,
			VariableDeclarator,
		},
		GetSpan,
		Span,
	},
	Traverse::{Visit, walk},
};
use serde::{Deserialize, Serialize};

use crate::Schema::Protocol::{
	Parse::Parse_Program::Fn as Parse_Program,
	SchemaProtocolRow as Protocol,
};
