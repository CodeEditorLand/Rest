//! # Rewrite::Shapes::Program::Contract::Effect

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

use oxc_allocator::Allocator;

use oxc_ast::ast::{
	ArrayPatternElement,
	BindingPattern,
	CallExpression,
	Expression,
	ExpressionStatement,
	MemberExpression,
	NewExpression,
	ObjectPattern,
	VariableDeclaration,
};

use oxc_ast_visit::{Visit, walk};

use oxc_span::SourceType;

use crate::Patch;
