//! # Rewrite::Shapes::Program::Match::_Member_Guard

/// Keep the otherwise unused `MemberExpression` import referenced.
#[allow(dead_code)]
fn Fn(_Each:&MemberExpression<'_>) {}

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
