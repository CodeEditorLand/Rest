//! # Schema::Protocol::Parse::Is_Shape_Name: whether `Name` is a `*Shape` interface name, optionally digit-suffixed (`Shape2`)

/// Whether `Name` is a `*Shape` interface name, optionally digit-suffixed
/// (`Shape2`).
pub(crate) fn Fn(Name: &str) -> bool {
	if Name.ends_with("Shape") {
		return true;
	}

	let Trimmed = Name.trim_end_matches(|Each: char| Each.is_ascii_digit());

	Trimmed.len() < Name.len() && Trimmed.ends_with("Shape")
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
