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

use crate::{
	Patch,
	Rewrite::Shapes::Program::Contract::{
		Find::Enum as Find,
		Place::Enum as Place,
	},
};
