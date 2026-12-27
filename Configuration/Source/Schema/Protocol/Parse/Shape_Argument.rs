//! # Schema::Protocol::Parse::Shape_Argument

/// Reads the shape type argument from `createProxyIdentifier<Shape>('Name')`.
pub(crate) fn Fn(Call:&CallExpression<'_>) -> Option<String> {
	let Arguments = Call.type_arguments.as_ref()?;

	let TSType::TSTypeReference(Reference) = Arguments.params.first()? else {
		return None;
	};

	Type_Name(&Reference.type_name)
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

use crate::Schema::Protocol::Signature::Type_Name::Fn as Type_Name;
