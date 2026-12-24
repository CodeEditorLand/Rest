//! # Rewrite::Shapes::Program::Contract::Outcome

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


/// What one application did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	/// The programs were placed.
	Rewritten(String),

	/// The marker was already present.
	AlreadyPresent,

	/// The shape matched nothing.
	Absent(String),

	/// The shape matched more than once.
	Ambiguous(String, usize),

	/// The module did not parse or the edit set was refused.
	Refused(String),
}
