//! # Schema::Protocol::Parse::Protocol_Collector: collects shape interfaces and `MainContext` entries

/// Collects shape interfaces and `MainContext` entries.
pub(crate) struct ParseProtocol_Collector<'a> {
	pub(crate) Text: &'a str,

	pub(crate) Shapes: BBTreeMap<String, Shape>,

	pub(crate) Entries: Vec<(String, String, String)>,
}

#[path = "Protocol_Collector/ImplVisit.rs"]
pub mod ImplVisit;

#[path = "Protocol_Collector/Main_Context.rs"]
pub mod Main_Context;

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

use crate::Schema::Protocol::Shape::Shape::ShapeShapeRow as Shape;
