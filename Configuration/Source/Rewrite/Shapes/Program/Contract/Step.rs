//! # Rewrite::Shapes::Program::Contract::Step: one program and where it goes

/// One program and where it goes.
#[derive(Debug, Clone, Copy)]
pub struct ContractStepRow {
	/// The shape to match.
	pub Find: Find,

	/// Where the program goes relative to the match.
	pub Place: Place,

	/// The path of the program under `Program/` (the live copy's key).
	pub Path: &'static str,

	/// The embedded program source to place (fallback when no live copy).
	pub Program: &'static str,
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{
				ArrayPatternElement,
				BindingPattern,
				CallExpression,
				Expression,
				ExpressionStatement,
				MemberExpression,
				NewExpression,
				ObjectPattern,
				VariableDeclaration,
			},
			SourceType,
		},
		Traverse::{Visit, walk},
	},
};

use crate::Rewrite::Shapes::Program::Contract::{
	Find::ContractFind as Find,
	Place::ContractPlace as Place,
};
