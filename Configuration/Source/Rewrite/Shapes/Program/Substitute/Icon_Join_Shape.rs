//! # Rewrite::Shapes::Program::Substitute::Icon_Join_Shape


/// The icon rules join expression for one collection name (from
/// `Icon/JoinShape.ts`).
pub fn Fn(Subject:&str) -> String {
	Render(&Live("Icon/JoinShape", Program!("Icon/JoinShape")), Subject, &[])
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
