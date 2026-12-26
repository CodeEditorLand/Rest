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
