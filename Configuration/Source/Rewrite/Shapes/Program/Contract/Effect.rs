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
