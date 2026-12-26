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

use oxc_allocator::Allocator;

use oxc_ast::ast::{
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

use oxc_ast_visit::{Visit, walk};

use oxc_span::{GetSpan, Span};

use serde::{Deserialize, Serialize};

use crate::Schema::Protocol::Shape::Shape::Struct as Shape;
