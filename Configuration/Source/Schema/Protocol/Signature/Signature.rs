//! # Schema::Protocol::Signature::Signature: builds a host method signature from a `TSMethodSignature`

/// Builds a host method signature from a `TSMethodSignature`.
pub fn Fn(Method: &TSMethodSignature<'_>, Text: &str) -> Host_Method {
	Signature_Named("", Method, Text)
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
	Shape::Host_Method::ShapeHost_Method as Host_Method,
	Signature::Signature_Named::Fn as Signature_Named,
};
