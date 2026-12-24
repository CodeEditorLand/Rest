//! # Rewrite::Shapes::Program::Render::Fill_Scripts


/// Substitute the script lines for the bootstrap's `__LAND_SCRIPTS__`
/// placeholder.
pub(crate) fn Fn(Program:&str, Lines:&str) -> String {
	let Text = Program.trim_end();

	Text.replace("__LAND_SCRIPTS__;", Lines).replace("__LAND_SCRIPTS__", Lines)
}

use oxc_allocator::Allocator;
use oxc_ast::ast::ArrayPatternElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ExpressionStatement;
use oxc_ast::ast::MemberExpression;
use oxc_ast::ast::NewExpression;
use oxc_ast::ast::ObjectPattern;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::SourceType;

use crate::Patch;
