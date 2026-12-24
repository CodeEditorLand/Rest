//! # Rewrite::Shapes::Program::Substitute::OutputFolder_Catch_Handler


/// The output-folder rejection handler (from `OutputFolder/Catch.ts`).
pub fn Fn() -> String {
	Render(
		&Live("OutputFolder/Catch", Program!("OutputFolder/Catch")),
		"",
		&[("__LAND_UNDEFINED__", "undefined")],
	)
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
use crate::Rewrite::Shapes::Program::Boot::Live::Fn as Live;
use crate::Rewrite::Shapes::Program::Render::Render::Fn as Render;
use crate::Rewrite::Shapes::Program::Program;
