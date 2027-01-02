//! # Schema::Protocol::Names::Collect_Conditional_Names: collects names from all four branches of a conditional type

/// Collects names from all four branches of a conditional type.
pub(crate) fn Fn(
	Conditional: &TSConditionalType<'_>,

	Out: &mut BBTreeSet<String>,
) {
	Collect_Type_Names(&Conditional.check_type, Out);

	Collect_Type_Names(&Conditional.extends_type, Out);

	Collect_Type_Names(&Conditional.true_type, Out);

	Collect_Type_Names(&Conditional.false_type, Out);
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

use crate::Schema::Protocol::Names::Collect_Type_Names::Fn as Collect_Type_Names;
