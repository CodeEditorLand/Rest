//! # Schema::Protocol::Names::Collect_Type_Names


/// Collects type reference names recursively from a type node.
pub fn Fn(Type:&TSType<'_>, Out:&mut BBTreeSet<String>) {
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
							Fn(
								&Annotation.type_annotation,
								Out,
							);
						}
					},

					TSSignature::TSMethodSignature(Method) => {
						for Param in &Method.params.items {
							if let Some(Annotation) = &Param.type_annotation {
								Fn(
									&Annotation.type_annotation,
									Out,
								);
							}
						}

						if let Some(Annotation) = &Method.return_type {
							Fn(
								&Annotation.type_annotation,
								Out,
							);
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
use crate::Schema::Protocol::Signature::Type_Name::Fn as Type_Name;
use crate::Schema::Protocol::Names::Collect_Union_Names::Fn as Collect_Union_Names;
use crate::Schema::Protocol::Names::Collect_Intersection_Names::Fn as Collect_Intersection_Names;
use crate::Schema::Protocol::Names::Collect_Conditional_Names::Fn as Collect_Conditional_Names;
use crate::Schema::Protocol::Names::Collect_Function_Names::Fn as Collect_Function_Names;
