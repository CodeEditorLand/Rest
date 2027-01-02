//! # Schema::Protocol::Parse::String_Argument: reads the first string literal argument from `createProxyIdentifier('Name')`

/// Reads the first string literal argument from
/// `createProxyIdentifier('Name')`.
pub(crate) fn Fn(Call: &CallExpression<'_>) -> Option<String> {
	let Argument::StringLiteral(Literal) = Call.arguments.first()? else {
		return None;
	};

	Literal.value.as_str().map(|Each| Each.to_string())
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
