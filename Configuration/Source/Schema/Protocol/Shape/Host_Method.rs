//! # Schema::Protocol::Shape::Host_Method


/// A parsed shape method signature from `extHost.protocol.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Canonical host channel identifier (or shape name for `Shapes` entries
	/// without a `MainContext` channel).
	pub Channel:String,

	/// Host method name (`$...`).
	pub Method:String,

	/// Parameter names, types, optionality and rest flag, in declaration
	/// order.
	#[serde(default)]
	pub Params:Vec<Param_Signature>,

	/// All type reference names found in parameter types, sorted/deduped.
	#[serde(default)]
	pub Param_Types:BBTreeSet<String>,

	/// Compact return type text.
	pub Return:String,

	/// All type reference names found in the return type.
	#[serde(default)]
	pub Return_Names:BBTreeSet<String>,

	/// Return is `Thenable<T | undefined>` / `Promise<T | undefined>`.
	pub Return_Optional_Thenable:bool,

	/// Return is `void` / `Thenable<void>` / `Promise<void>`.
	pub Return_Void:bool,

	/// Generic type parameters as compact source slices, in declaration order.
	#[serde(default)]
	pub Type_Params:Vec<String>,

	/// Method is an event callback (`$on*`).
	#[serde(default)]
	pub Event:bool,

	/// Method is a registration callback (`$register*`).
	#[serde(default)]
	pub Register:bool,
}

use bbtree::unsync::BBTreeMap;
use bbtree::unsync::BBTreeSet;
use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::FormalParameter;
use oxc_ast::ast::ObjectExpression;
use oxc_ast::ast::ObjectPropertyKind;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::TSConditionalType;
use oxc_ast::ast::TSFunctionType;
use oxc_ast::ast::TSInterfaceDeclaration;
use oxc_ast::ast::TSIntersectionType;
use oxc_ast::ast::TSMethodSignature;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSTupleElement;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::TSTypeReference;
use oxc_ast::ast::TSUnionType;
use oxc_ast::ast::VariableDeclarator;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::GetSpan;
use oxc_span::Span;
use serde::Deserialize;
use serde::Serialize;
use crate::Schema::Protocol::Shape::Channel::Struct as Channel;
use crate::Schema::Protocol::Shape::Param_Signature::Struct as Param_Signature;
