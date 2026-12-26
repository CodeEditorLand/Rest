//! # Rewrite::Shapes::Program::Match::Binding_Name

/// The binding identifier of a simple declarator.
pub(crate) fn Fn<'s>(Pattern:&'s BindingPattern<'_>) -> Option<&'s str> {

	match Pattern {
		BindingPattern::BindingIdentifier(Ident) => Some(Ident.name.as_str()),

		_ => None,
	}
}

use oxc_allocator::Allocator;

use oxc_ast::ast::{
	ArrayPatternElement,
	BindingPattern,
	CallExpression,
	Expression,
	ExpressionStatement,
	MemberExpression,
	NewExpression,
	ObjectPattern,
	VariableDeclaration,
};

use oxc_ast_visit::{Visit, walk};

use oxc_span::SourceType;

use crate::Patch;
