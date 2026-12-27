//! # Schema::Protocol::Parse::Protocol_Collector

/// Collects shape interfaces and `MainContext` entries.
pub(crate) struct Struct<'a> {
	pub(crate) Text:&'a str,

	pub(crate) Shapes:BBTreeMap<String, Shape>,

	pub(crate) Entries:Vec<(String, String, String)>,
}

#[path = "Protocol_Collector/ImplVisit.rs"]
pub mod ImplVisit;

#[path = "Protocol_Collector/Main_Context.rs"]
pub mod Main_Context;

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

use crate::Schema::Protocol::Shape::Shape::Struct as Shape;
