//! # Rewrite::Shapes::Program::Render::Locate

/// The byte spans of the nodes matching one shape.
pub(crate) fn Fn(
	Program:&oxc_ast::ast::Program<'_>,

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

	Matcher.visit_program(Program);

	Matcher.Hits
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
	Rewrite::Shapes::Program::{
		Contract::Find::Enum as Find,
		Match::Matcher::Struct as Matcher,
	},
};
