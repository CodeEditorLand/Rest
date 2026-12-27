//! # Schema::Protocol::Signature::Has_Undefined

/// Whether a type is `undefined` or a union containing `undefined`.
pub(crate) fn Fn(Type:&TSType<'_>) -> bool {
	match Type {
		TSType::TSUndefinedKeyword(_) => true,

		TSType::TSUnionType(Union) => Union.types.iter().any(Fn),

		TSType::TSParenthesizedType(Paren) => Fn(&Paren.type_annotation),

		_ => false,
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
