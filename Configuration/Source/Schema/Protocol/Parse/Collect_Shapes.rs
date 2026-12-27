//! # Schema::Protocol::Parse::Collect_Shapes

/// Collects every `*Shape` interface and its method signatures without
/// requiring `MainContext` entries.
pub fn Fn<'a>(
	Program:&Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,

	Text:&'a str,
) -> BBTreeMap<String, Shape> {
	let mut Collector = Protocol_Collector {
		Text,

		Shapes:BBTreeMap::new(),

		Entries:Vec::new(),
	};

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Shapes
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

use crate::Schema::Protocol::{
	Parse::Protocol_Collector::Struct as Protocol_Collector,
	Shape::Shape::Struct as Shape,
};
