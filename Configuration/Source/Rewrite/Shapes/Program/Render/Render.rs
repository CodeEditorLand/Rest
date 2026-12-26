//! # Rewrite::Shapes::Program::Render::Render

/// Render one program expression: substitute the anchor and named values, then
/// drop the trailing `;` a statement program carries so it can stand in an
/// expression position.
pub fn Fn(Program:&str, Anchor:&str, Values:&[(&str, &str)]) -> String {

	Render_Program(Program, Anchor, Values)
		.trim_end()
		.trim_end_matches(';')
		.to_string()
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

use crate::{
	Patch,
	Rewrite::Shapes::Program::Render::Render_Program::Fn as Render_Program,
};
