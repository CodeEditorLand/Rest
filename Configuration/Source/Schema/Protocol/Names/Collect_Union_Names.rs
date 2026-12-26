//! # Schema::Protocol::Names::Collect_Union_Names

/// Collects names from every member of a union type.
pub(crate) fn Fn(Union:&TSUnionType<'_>, Out:&mut BBTreeSet<String>) {

	for Each in &Union.types {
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
