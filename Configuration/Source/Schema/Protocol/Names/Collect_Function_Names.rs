//! # Schema::Protocol::Names::Collect_Function_Names

/// Collects names from a function type's parameters and return type.
pub(crate) fn Fn(Function:&TSFunctionType<'_>, Out:&mut BBTreeSet<String>) {
	for Param in &Function.params.items {
		if let Some(Annotation) = &Param.type_annotation {
			Collect_Type_Names(&Annotation.type_annotation, Out);
		}
	}

	Collect_Type_Names(&Function.return_type.type_annotation, Out);
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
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
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::{GetSpan, Span};
use serde::{Deserialize, Serialize};

use crate::Schema::Protocol::Names::Collect_Type_Names::Fn as Collect_Type_Names;
