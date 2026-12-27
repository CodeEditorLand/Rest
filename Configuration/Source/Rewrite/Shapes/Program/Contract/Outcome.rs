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

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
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
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::SourceType;

use crate::Patch;
