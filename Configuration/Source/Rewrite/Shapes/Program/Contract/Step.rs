//! # Rewrite::Shapes::Program::Contract::Step

/// One program and where it goes.
#[derive(Debug, Clone, Copy)]
pub struct Struct {

	/// The shape to match.
	pub Find:Find,

	/// Where the program goes relative to the match.
	pub Place:Place,

	/// The path of the program under `Program/` (the live copy's key).
	pub Path:&'static str,

	/// The embedded program source to place (fallback when no live copy).
	pub Program:&'static str,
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

use crate::{
	Patch,
	Rewrite::Shapes::Program::Contract::{
		Find::Enum as Find,
		Place::Enum as Place,
	},
};
