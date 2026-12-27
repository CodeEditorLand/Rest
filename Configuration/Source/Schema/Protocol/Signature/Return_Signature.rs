//! # Schema::Protocol::Signature::Return_Signature

/// Builds return type facts from the return annotation.
pub(crate) fn Fn(
	Annotation:Option<&TSTypeAnnotation<'_>>,

	Text:&str,
) -> (String, BBTreeSet<String>, bool, bool) {
	let Some(Annotation) = Annotation else {
		return (String::new(), BBTreeSet::new(), false, false);
	};

	let Type = &Annotation.type_annotation;

	let mut Names = BBTreeSet::new();

	Collect_Type_Names(Type, &mut Names);

	let Text_Value = crate::Schema::Collect::Slice::Fn(Text, Type.span());

	(
		Text_Value,
		Names,
		Thenable_Argument(Type).is_some_and(|Argument| Has_Undefined(Argument)),
		Void_Like(Type) || Thenable_Argument(Type).is_some_and(Void_Like),
	)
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
	Names::Collect_Type_Names::Fn as Collect_Type_Names,
	Signature::{
		Has_Undefined::Fn as Has_Undefined,
		Thenable_Argument::Fn as Thenable_Argument,
		Void_Like::Fn as Void_Like,
	},
};
