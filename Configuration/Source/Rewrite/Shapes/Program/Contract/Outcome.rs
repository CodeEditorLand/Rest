//! # Rewrite::Shapes::Program::Contract::Outcome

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
