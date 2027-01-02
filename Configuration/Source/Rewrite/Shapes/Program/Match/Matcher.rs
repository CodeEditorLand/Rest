//! # Rewrite::Shapes::Program::Match::Matcher: the visitor that collects the spans of the nodes matching one shape

/// The visitor that collects the spans of the nodes matching one shape.
pub(crate) struct MatchMatcher {
	/// The shape to match.
	pub(crate) Find: Find,

	/// The byte spans recorded so far.
	pub(crate) Hits: Vec<(usize, usize)>,
}

pub mod ImplVisit;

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

use crate::Rewrite::Shapes::Program::Contract::Find::ContractFind as Find;
