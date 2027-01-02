//! # Schema::Protocol::Signature::Signature_Named: builds a host method signature with the exact method name, setting `Event` (`$on*`) and `Register` (`$register*`) flags

/// Builds a host method signature with the exact method name, setting `Event`
/// (`$on*`) and `Register` (`$register*`) flags.
pub fn Fn(
	Name: &str,

	Method: &TSMethodSignature<'_>,

	Text: &str,
) -> Host_Method {
	let mut Params: Vec<Param_Signature> = Vec::new();

	let mut Param_Types: BBTreeSet<String> = BBTreeSet::new();

	for Param in &Method.params.items {
		let mut Types: BBTreeSet<String> = BBTreeSet::new();

		let Type = match Param.type_annotation.as_deref() {
			Some(Annotation) => {
				Collect_Type_Names(&Annotation.type_annotation, &mut Types);

				crate::Schema::Collect::Slice::Fn(
					Text,
					Annotation.type_annotation.span(),
				)
			},

			None => String::new(),
		};

		Param_Types.extend(Types);

		Params.push(Param_Signature {
			Name: crate::Schema::API::Pattern_Name::Fn(&Param.pattern, Text),

			Type,

			Optional: Param.optional,

			Rest: false,
		});
	}

	if let Some(Rest) = &Method.params.rest {
		let mut Types: BBTreeSet<String> = BBTreeSet::new();

		let Type = match Rest.type_annotation.as_deref() {
			Some(Annotation) => {
				Collect_Type_Names(&Annotation.type_annotation, &mut Types);

				crate::Schema::Collect::Slice::Fn(
					Text,
					Annotation.type_annotation.span(),
				)
			},

			None => String::new(),
		};

		Param_Types.extend(Types);

		Params.push(Param_Signature {
			Name: crate::Schema::API::Pattern_Name::Fn(
				&Rest.rest.argument,
				Text,
			),

			Type,

			Optional: true,

			Rest: true,
		});
	}

	let Type_Params: Vec<String> = Method
		.type_parameters
		.as_ref()
		.map(|Declaration| {
			Declaration
				.params
				.iter()
				.map(|Each| {
					crate::Schema::Collect::Slice::Fn(Text, Each.span())
				})
				.collect()
		})
		.unwrap_or_default();

	let (Return, Return_Names, Return_Optional_Thenable, Return_Void) =
		Return_Signature(Method.return_type.as_deref(), Text);

	Host_Method {
		Channel: String::new(),

		Method: Name.to_string(),

		Params,

		Param_Types,

		Return,

		Return_Names,

		Return_Optional_Thenable,

		Return_Void,

		Type_Params,

		Event: Name.starts_with("$on"),

		Register: Name.starts_with("$register"),
	}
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
	Names::Collect_Type_Names::Fn as Collect_Type_Names,
	Shape::{
		Channel::ShapeChannelRow as Channel,
		Host_Method::ShapeHost_Method as Host_Method,
		Param_Signature::ShapeParam_Signature as Param_Signature,
	},
	Signature::Return_Signature::Fn as Return_Signature,
};
