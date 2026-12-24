//! # Rewrite::Shapes::Program::Contract::Effect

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


/// What a program set asks its caller to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	/// The programs were placed; the module's new text.
	Rewritten(String),

	/// The marker was already present; the module is correct as is.
	Satisfied,

	/// The set could not be applied; the reason, named.
	Refused(String),
}

pub mod Of;
