//! # Rewrite::Shapes::Program::Substitute::Loader_Base_URL_For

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


/// The loader base URL for one application path (from `Loader/BaseURL.ts`).
pub fn Fn(Application:&str) -> String {
	Render(
		&Live("Loader/BaseURL", Program!("Loader/BaseURL")),
		"",
		&[("__LAND_APPLICATION__", Application)],
	)
}
