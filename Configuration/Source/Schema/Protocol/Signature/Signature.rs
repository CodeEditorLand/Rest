//! # Schema::Protocol::Signature::Signature

/// Builds a host method signature from a `TSMethodSignature`.
pub fn Fn(Method:&TSMethodSignature<'_>, Text:&str) -> Host_Method {

	Signature_Named("", Method, Text)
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
	Shape::Host_Method::Struct as Host_Method,
	Signature::Signature_Named::Fn as Signature_Named,
};
