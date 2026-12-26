//! # Rewrite::Shapes::Program::Render::Fill_Scripts

/// Substitute the script lines for the bootstrap's `__LAND_SCRIPTS__`
/// placeholder.
pub(crate) fn Fn(Program:&str, Lines:&str) -> String {

	let Text = Program.trim_end();

	Text.replace("__LAND_SCRIPTS__;", Lines).replace("__LAND_SCRIPTS__", Lines)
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
