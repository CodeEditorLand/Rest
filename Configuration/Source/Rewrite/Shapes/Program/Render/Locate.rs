//! # Rewrite::Shapes::Program::Render::Locate

/// The byte spans of the nodes matching one shape.
pub(crate) fn Fn(
	Program:&Syntactic::TypeScript::Oxc::Ast::ast::Program<'_>,

	Text:&str,

	Find:&Find,
) -> Vec<(usize, usize)> {

	match Find {
		Find::Module => {
			return vec![(0, Text.len())];
		},

		_ => {},
	}

	let mut Matcher = Matcher { Find:*Find, Hits:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Matcher);

	Matcher.Hits
}

use Syntactic::TypeScript::{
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
};

use crate::{
	Rewrite::Shapes::Program::{
		Contract::Find::Enum as Find,
		Match::Matcher::Struct as Matcher,
	},
};

use Syntactic::Text::Patch as Patch;
