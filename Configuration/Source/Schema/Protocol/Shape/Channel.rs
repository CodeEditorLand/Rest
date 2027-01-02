//! # Schema::Protocol::Shape::Channel: one `MainThread*` channel with its shape methods

/// One `MainThread*` channel with its shape methods.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeChannelRow {
	/// Canonical channel identifier.
	pub Name: String,

	/// Context key used to obtain the proxy.
	pub Context_Key: String,

	/// Shape interface name backing the channel.
	pub Shape: String,

	/// Method name -> parsed host method signature.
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

use crate::Schema::Protocol::Shape::{
	Host_Method::ShapeHost_Method as Host_Method,
	Shape::ShapeShapeRow as Shape,
};
