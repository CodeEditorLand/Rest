//! # Schema::Protocol::Signature::Void_Like: whether a type is `void`, or a union of only `void`/`undefined`

/// Whether a type is `void`, or a union of only `void`/`undefined`.
pub(crate) fn Fn(Type: &TSType<'_>) -> bool {
	match Type {
		TSType::TSVoidKeyword(_) => true,

		TSType::TSUndefinedKeyword(_) => true,

		TSType::TSUnionType(Union) => Union.types.iter().all(Fn),

		TSType::TSParenthesizedType(Paren) => Fn(&Paren.type_annotation),

		_ => false,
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
