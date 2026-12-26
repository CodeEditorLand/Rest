//! # Schema::Protocol::Names::Collect_Intersection_Names

/// Collects names from every member of an intersection type.
pub(crate) fn Fn(
	Intersection:&TSIntersectionType<'_>,

	Out:&mut BBTreeSet<String>,
) {

	for Each in &Intersection.types {
		Collect_Type_Names(Each, Out);
	}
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

use crate::Schema::Protocol::Names::Collect_Type_Names::Fn as Collect_Type_Names;
