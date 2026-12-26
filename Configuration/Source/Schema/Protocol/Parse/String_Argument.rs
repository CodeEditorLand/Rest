//! # Schema::Protocol::Parse::String_Argument

/// Reads the first string literal argument from
/// `createProxyIdentifier('Name')`.
pub(crate) fn Fn(Call:&CallExpression<'_>) -> Option<String> {

	let Argument::StringLiteral(Literal) = Call.arguments.first()? else {
		return None;
	};

	Literal.value.as_str().map(|Each| Each.to_string())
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
