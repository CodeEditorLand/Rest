//! # Schema::Protocol::Signature::Type_Name: reads a type name from an identifier or qualified name (last segment)

/// Reads a type name from an identifier or qualified name (last segment).
pub fn Fn(Name: &TSTypeName<'_>) -> Option<String> {
	match Name {
		TSTypeName::IdentifierReference(ID) => Some(ID.name.to_string()),

		TSTypeName::QualifiedName(Qualified) => {
			Some(Qualified.right.name.to_string())
		},

		_ => None,
	}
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
