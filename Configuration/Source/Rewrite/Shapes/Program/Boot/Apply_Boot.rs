//! # Rewrite::Shapes::Program::Boot::Apply_Boot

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
use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Program::Marker::Boot_Marker::Const as Boot_Marker;
use crate::Rewrite::Shapes::Program::Boot::Boot::Fn as Boot;
use crate::Rewrite::Shapes::Program::Fn as Sibling_Fn;


/// Apply the `Boot` programs to the loader's module, after the loader rewrite.
pub fn Fn(Text:&str) -> Effect {
	Effect::Of("boot", Sibling_Fn(Text, Boot_Marker, Boot()))
}
