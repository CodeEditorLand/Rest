//! # Schema::Protocol::Shape::Shape: one `*Shape` interface and its parsed method signatures

/// One `*Shape` interface and its parsed method signatures.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeShapeRow {
	/// Exact shape interface name (`ExtHostLanguageFeaturesShape`, ...).
	pub Name: String,

	/// `extends` heritage interface names in source order.
	#[serde(default)]
	pub Extends: Vec<String>,

	/// Method name -> parsed signature.
	#[serde(default)]
	pub Methods: BBTreeMap<String, Host_Method>,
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

use crate::Schema::Protocol::Shape::Host_Method::ShapeHost_Method as Host_Method;
