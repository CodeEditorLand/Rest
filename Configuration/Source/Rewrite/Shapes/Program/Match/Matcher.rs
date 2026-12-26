//! # Rewrite::Shapes::Program::Match::Matcher

/// The visitor that collects the spans of the nodes matching one shape.
pub(crate) struct Struct {

	/// The shape to match.
	pub(crate) Find:Find,

	/// The byte spans recorded so far.
	pub(crate) Hits:Vec<(usize, usize)>,
}

pub mod ImplVisit;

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

use crate::{Patch, Rewrite::Shapes::Program::Contract::Find::Enum as Find};
