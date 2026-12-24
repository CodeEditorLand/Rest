//! # Rewrite::Shapes::Program::Render::Render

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
use crate::Rewrite::Shapes::Program::Render::Render_Program::Fn as Render_Program;


/// Render one program expression: substitute the anchor and named values, then
/// drop the trailing `;` a statement program carries so it can stand in an
/// expression position.
pub fn Fn(Program:&str, Anchor:&str, Values:&[(&str, &str)]) -> String {
	Render_Program(Program, Anchor, Values)
		.trim_end()
		.trim_end_matches(';')
		.to_string()
}
