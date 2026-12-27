//! # Rewrite::Shapes::Program::Match::Matcher

/// The visitor that collects the spans of the nodes matching one shape.
pub(crate) struct Struct {
	/// The shape to match.
	pub(crate) Find:Find,

	/// The byte spans recorded so far.
	pub(crate) Hits:Vec<(usize, usize)>,
}

pub mod ImplVisit;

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

use crate::{Patch, Rewrite::Shapes::Program::Contract::Find::Enum as Find};
