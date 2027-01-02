//! # Schema::Protocol::Parse::Shape_Methods: builds one shape's method map with exact names, flags and rich parameter and type facts

/// Builds one shape's method map with exact names, flags and rich parameter
/// and type facts.
pub fn Fn(
	Shape_Name: &str,

	Interface: &TSInterfaceDeclaration<'_>,

	Text: &str,
) -> BBTreeMap<String, Host_Method> {
	let mut Methods: BBTreeMap<String, Host_Method> = BBTreeMap::new();

	for Member in &Interface.body.body {
		let TSSignature::TSMethodSignature(Method) = Member else {
			continue;
		};

		let Some(Method_Name) =
			crate::Schema::Collect::Key_Name::Fn(&Method.key)
		else {
			continue;
		};

		let mut Signature = Signature_Named(&Method_Name, Method, Text);

		Signature.Channel = Shape_Name.to_string();

		Methods.insert(Method_Name, Signature);
	}

	Methods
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

use crate::Schema::Protocol::{
	Shape::{
		Channel::ShapeChannelRow as Channel,
		Host_Method::ShapeHost_Method as Host_Method,
	},
	Signature::{
		Signature::Fn as Signature,
		Signature_Named::Fn as Signature_Named,
	},
};
