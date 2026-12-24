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
use oxc_ast::ast::ArrayPatternElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ExpressionStatement;
use oxc_ast::ast::MemberExpression;
use oxc_ast::ast::NewExpression;
use oxc_ast::ast::ObjectPattern;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::SourceType;

use crate::Patch;
use crate::Rewrite::Shapes::Program::Contract::Find::Enum as Find;
use crate::Rewrite::Shapes::Program::Match::Matcher::Struct as Matcher;
