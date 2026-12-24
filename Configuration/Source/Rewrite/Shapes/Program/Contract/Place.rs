//! # Rewrite::Shapes::Program::Contract::Place


/// Where the program goes relative to the match.
#[derive(Debug, Clone, Copy)]
pub enum Enum {
	/// At the top of the module.
	Prepend,

	/// Before the matched statement.
	Before,

	/// After the matched statement.
	After,

	/// In place of the matched expression.
	Wrap,

	/// In place of the matched statement.
	Replace,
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
