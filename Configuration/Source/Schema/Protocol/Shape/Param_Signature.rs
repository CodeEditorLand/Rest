//! # Schema::Protocol::Shape::Param_Signature: one parsed parameter of a shape method signature

/// One parsed parameter of a shape method signature.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeParam_Signature {
	/// Exact parameter identifier (or pattern text for a destructured
	/// parameter).
	pub Name: String,

	/// Compact type text from the annotation (`string`, `CancellationToken`).
	pub Type: String,

	/// Whether the parameter can be omitted (`?` or a trailing rest
	/// parameter).
	pub Optional: bool,

	/// Whether the parameter is a trailing rest parameter (`...items`).
	pub Rest: bool,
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
