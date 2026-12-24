//! # Schema::Protocol::Signature::Return_Signature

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
use crate::Schema::Protocol::Signature::Thenable_Argument::Fn as Thenable_Argument;
use crate::Schema::Protocol::Signature::Has_Undefined::Fn as Has_Undefined;
use crate::Schema::Protocol::Signature::Void_Like::Fn as Void_Like;
use crate::Schema::Protocol::Names::Collect_Type_Names::Fn as Collect_Type_Names;


/// Builds return type facts from the return annotation.
pub(crate) fn Fn(
	Annotation:Option<&TSTypeAnnotation<'_>>,

	Text:&str,
) -> (String, BBTreeSet<String>, bool, bool) {
	let Some(Annotation) = Annotation else {
		return (String::new(), BBTreeSet::new(), false, false);
	};

	let Type = &Annotation.type_annotation;

	let mut Names = BBTreeSet::new();

	Collect_Type_Names(Type, &mut Names);

	let Text_Value = crate::Schema::Collect::Slice::Fn(Text, Type.span());

	(
		Text_Value,
		Names,
		Thenable_Argument(Type).is_some_and(|Argument| Has_Undefined(Argument)),
		Void_Like(Type) || Thenable_Argument(Type).is_some_and(Void_Like),
	)
}
