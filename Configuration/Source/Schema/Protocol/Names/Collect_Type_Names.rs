//! # Schema::Protocol::Names::Collect_Type_Names: collects type reference names recursively from a type node

/// Collects type reference names recursively from a type node.
pub fn Fn(Type: &TSType<'_>, Out: &mut BBTreeSet<String>) {
	match Type {
		TSType::TSTypeReference(Reference) => {
			if let Some(Name) = Type_Name(&Reference.type_name) {
				Out.insert(Name);
			}

			if let Some(Arguments) = &Reference.type_arguments {
				for Param in &Arguments.params {
					Fn(Param, Out);
				}
			}
		},

		TSType::TSUnionType(Union) => {
			Collect_Union_Names(Union, Out);
		},

		TSType::TSIntersectionType(Intersection) => {
			Collect_Intersection_Names(Intersection, Out);
		},

		TSType::TSArrayType(Array) => {
			Fn(&Array.element_type, Out);
		},

		TSType::TSTypeOperatorType(Operator) => {
			Fn(&Operator.type_annotation, Out);
		},

		TSType::TSParenthesizedType(Paren) => {
			Fn(&Paren.type_annotation, Out);
		},

		TSType::TSTypeLiteral(Literal) => {
			for Member in &Literal.members {
				match Member {
					TSSignature::TSPropertySignature(Property) => {
						if let Some(Annotation) = &Property.type_annotation {
							Fn(&Annotation.type_annotation, Out);
						}
					},

					TSSignature::TSMethodSignature(Method) => {
						for Param in &Method.params.items {
							if let Some(Annotation) = &Param.type_annotation {
								Fn(&Annotation.type_annotation, Out);
							}
						}

						if let Some(Annotation) = &Method.return_type {
							Fn(&Annotation.type_annotation, Out);
						}
					},

					_ => {},
				}
			}
		},

		TSType::TSTupleType(Tuple) => {
			for Element in &Tuple.element_types {
				if let Some(Type) = Element.as_ts_type() {
					Fn(Type, Out);
				}
			}
		},

		TSType::TSConditionalType(Conditional) => {
			Collect_Conditional_Names(Conditional, Out);
		},

		TSType::TSIndexedAccessType(Indexed) => {
			Fn(&Indexed.object_type, Out);

			Fn(&Indexed.index_type, Out);
		},

		TSType::TSFunctionType(Function) => {
			Collect_Function_Names(Function, Out);
		},

		_ => {},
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
	Names::{
		Collect_Conditional_Names::Fn as Collect_Conditional_Names,
		Collect_Function_Names::Fn as Collect_Function_Names,
		Collect_Intersection_Names::Fn as Collect_Intersection_Names,
		Collect_Union_Names::Fn as Collect_Union_Names,
	},
	Signature::Type_Name::Fn as Type_Name,
};
