//! # Rewrite::Shapes::Program::Render::Locate: the byte spans of the nodes matching one shape

/// The byte spans of the nodes matching one shape.
pub(crate) fn Fn(
	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'_>,

	Text: &str,

	Find: &Find,
) -> Vec<(usize, usize)> {
	match Find {
		Find::Module => {
			return vec![(0, Text.len())];
		},

		_ => {},
	}

	let mut Matcher = Matcher { Find: *Find, Hits: Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Matcher);

	Matcher.Hits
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

use crate::Rewrite::Shapes::Program::{
	Contract::Find::ContractFind as Find,
	Match::Matcher::MatchMatcher as Matcher,
};
