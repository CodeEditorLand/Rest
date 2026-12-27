//! # Schema::Protocol::Signature::Type_Name

/// Reads a type name from an identifier or qualified name (last segment).
pub fn Fn(Name:&TSTypeName<'_>) -> Option<String> {
	match Name {
		TSTypeName::IdentifierReference(ID) => Some(ID.name.to_string()),

		TSTypeName::QualifiedName(Qualified) => {
			Some(Qualified.right.name.to_string())
		},

		_ => None,
	}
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
