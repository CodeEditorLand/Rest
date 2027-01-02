//! # Schema::Protocol::Parse::Protocol_Collector::Main_Context: read `key: createProxyIdentifier<Shape>('Name')` entries

impl<'a> ParseProtocol_Collector<'a> {
	/// Reads `key: createProxyIdentifier<Shape>('Name')` entries.
	pub(crate) fn Main_Context(
		Object: &ObjectExpression<'a>,

		Out: &mut Vec<(String, String, String)>,
	) {
		for Property in &Object.properties {
			let ObjectPropertyKind::ObjectProperty(Property) = Property else {
				continue;
			};

			let Some(Context_Key) =
				crate::Schema::Collect::Key_Name::Fn(&Property.key)
			else {
				continue;
			};

			if !Context_Key.starts_with("MainThread") {
				continue;
			}

			let Expression::CallExpression(Call) = &Property.value else {
				continue;
			};

			let Some(Shape) = Shape_Argument(Call) else {
				continue;
			};

			let Some(Name) = String_Argument(Call) else {
				continue;
			};

			Out.push((Context_Key, Shape, Name));
		}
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
	Parse::{
		Shape_Argument::Fn as Shape_Argument,
		String_Argument::Fn as String_Argument,
	},
	Shape::Shape::ShapeShapeRow as Shape,
};
use super::ParseProtocol_Collector;
