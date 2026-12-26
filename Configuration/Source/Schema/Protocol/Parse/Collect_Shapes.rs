//! # Schema::Protocol::Parse::Collect_Shapes

/// Collects every `*Shape` interface and its method signatures without
/// requiring `MainContext` entries.
pub fn Fn<'a>(
	Program:&oxc_ast::ast::Program<'a>,

	Text:&'a str,
) -> BBTreeMap<String, Shape> {

	let mut Collector = Protocol_Collector {
		Text,

		Shapes:BBTreeMap::new(),

		Entries:Vec::new(),
	};

	Collector.visit_program(Program);

	Collector.Shapes
}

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

use crate::Schema::Protocol::{
	Parse::Protocol_Collector::Struct as Protocol_Collector,
	Shape::Shape::Struct as Shape,
};
