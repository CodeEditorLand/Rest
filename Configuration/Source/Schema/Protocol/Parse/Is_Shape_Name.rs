//! # Schema::Protocol::Parse::Is_Shape_Name

/// Whether `Name` is a `*Shape` interface name, optionally digit-suffixed
/// (`Shape2`).
pub(crate) fn Fn(Name:&str) -> bool {
	if Name.ends_with("Shape") {
		return true;
	}

	let Trimmed = Name.trim_end_matches(|Each:char| Each.is_ascii_digit());

	Trimmed.len() < Name.len() && Trimmed.ends_with("Shape")
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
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
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::{GetSpan, Span};
use serde::{Deserialize, Serialize};
