//! # Schema::Protocol::Names::Collect_Function_Names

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
use crate::Schema::Protocol::Names::Collect_Type_Names::Fn as Collect_Type_Names;


/// Collects names from a function type's parameters and return type.
pub(crate) fn Fn(
	Function:&TSFunctionType<'_>,

	Out:&mut BBTreeSet<String>,
) {
	for Param in &Function.params.items {
		if let Some(Annotation) = &Param.type_annotation {
			Collect_Type_Names(&Annotation.type_annotation, Out);
		}
	}

	Collect_Type_Names(&Function.return_type.type_annotation, Out);
}
