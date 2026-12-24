//! # Rewrite::Shapes::Program::Substitute::Substitute_Re_Export_Default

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
use crate::Rewrite::Shapes::Program::Render::Render_Program::Fn as Render_Program;
use crate::Rewrite::Shapes::Program::Program;


/// The default re-export statement (from `Substitute/ReExportDefault.ts`).
pub fn Fn(Specifier:&str) -> String {
	Render_Program(
		&Live(
			"Substitute/ReExportDefault",
			Program!("Substitute/ReExportDefault"),
		),
		"",
		&[("__LAND_SPECIFIER__", Specifier)],
	)
}
