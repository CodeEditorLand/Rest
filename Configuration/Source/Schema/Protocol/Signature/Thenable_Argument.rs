//! # Schema::Protocol::Signature::Thenable_Argument: returns the first type argument of `Thenable<T>` / `Promise<T>`

/// Returns the first type argument of `Thenable<T>` / `Promise<T>`.
pub(crate) fn Fn<'a>(Type: &'a TSType<'a>) -> Option<&'a TSType<'a>> {
	let TSType::TSTypeReference(Reference) = Type else {
		return None;
	};

	let Name = Type_Name(&Reference.type_name)?;

	if Name != "Thenable" && Name != "Promise" {
		return None;
	}

	Reference.type_arguments.as_ref()?.params.first()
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

use crate::Schema::Protocol::Signature::Type_Name::Fn as Type_Name;
