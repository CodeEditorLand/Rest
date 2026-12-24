//! # Rewrite::Shapes::Program::Render::Script_Lines


/// One line per script, then the entry, rendered from an import program.
pub(crate) fn Fn(Program:&str, Entry:&str, Scripts:&[String]) -> String {
	let mut Lines:Vec<String> = Vec::new();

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
use crate::Rewrite::Shapes::Program::Render::Render_Program::Fn as Render_Program;
