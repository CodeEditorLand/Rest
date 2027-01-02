//! # Schema::Protocol::Shape::Host_Method: a parsed shape method signature from `extHost.protocol.ts`

/// A parsed shape method signature from `extHost.protocol.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeHost_Method {
	/// Canonical host channel identifier (or shape name for `Shapes` entries
	/// without a `MainContext` channel).
	pub Channel: String,

	/// Host method name (`$...`).
	pub Method: String,

	/// Parameter names, types, optionality and rest flag, in declaration
	/// order.
	#[serde(default)]
	pub Params: Vec<Param_Signature>,

	/// All type reference names found in parameter types, sorted/deduped.
	#[serde(default)]
	pub Param_Types: BBTreeSet<String>,

	/// Compact return type text.
	pub Return: String,

	/// All type reference names found in the return type.
	#[serde(default)]
	pub Return_Names: BBTreeSet<String>,

	/// Return is `Thenable<T | undefined>` / `Promise<T | undefined>`.
	pub Return_Optional_Thenable: bool,

	/// Return is `void` / `Thenable<void>` / `Promise<void>`.
	pub Return_Void: bool,

	/// Generic type parameters as compact source slices, in declaration order.
	#[serde(default)]
	pub Type_Params: Vec<String>,

	/// Method is an event callback (`$on*`).
	#[serde(default)]
	pub Event: bool,

	/// Method is a registration callback (`$register*`).
	#[serde(default)]
	pub Register: bool,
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
	Channel::ShapeChannelRow as Channel,
	Param_Signature::ShapeParam_Signature as Param_Signature,
};
