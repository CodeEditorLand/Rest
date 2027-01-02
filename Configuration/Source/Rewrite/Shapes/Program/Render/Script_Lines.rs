//! # Rewrite::Shapes::Program::Render::Script_Lines: one line per script, then the entry, rendered from an import program

/// One line per script, then the entry, rendered from an import program.
pub(crate) fn Fn(Program: &str, Entry: &str, Scripts: &[String]) -> String {
	let mut Lines: Vec<String> = Vec::new();

	for Each in Scripts {
		Lines.push(
			Render_Program(Program, "", &[("__LAND_ENTRY__", Each)])
				.trim()
				.to_string(),
		);
	}

	Lines.push(
		Render_Program(Program, "", &[("__LAND_ENTRY__", Entry)])
			.trim()
			.to_string(),
	);

	Lines.join("\n")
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

use crate::Rewrite::Shapes::Program::Render::Render_Program::Fn as Render_Program;
