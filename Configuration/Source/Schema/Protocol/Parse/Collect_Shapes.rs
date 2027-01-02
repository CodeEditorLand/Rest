//! # Schema::Protocol::Parse::Collect_Shapes: collects every `*Shape` interface and its method signatures without requiring `MainContext` entries

/// Collects every `*Shape` interface and its method signatures without
/// requiring `MainContext` entries.
pub fn Fn<'a>(
	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,

	Text: &'a str,
) -> BBTreeMap<String, Shape> {
	let mut Collector = Protocol_Collector {
		Text,

		Shapes: BBTreeMap::new(),

		Entries: Vec::new(),
	};

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Shapes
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
	Parse::Protocol_Collector::ParseProtocol_Collector as Protocol_Collector,
	Shape::Shape::ShapeShapeRow as Shape,
};
