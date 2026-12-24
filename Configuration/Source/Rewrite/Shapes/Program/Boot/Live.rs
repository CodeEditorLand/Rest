//! # Rewrite::Shapes::Program::Boot::Live


/// Read one compiled program from the live payload directory when a watch
/// session wrote it there, else the embedded copy.
pub(crate) fn Fn(Path:&str, Embedded:&'static str) -> String {
	crate::Rewrite::Contract::Live_Compiled::Fn("Program", Path, Embedded)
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
