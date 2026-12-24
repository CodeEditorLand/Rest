//! # Rewrite::Shapes::Program::Render::Strip_Header


/// Drop the leading comment header of a compiled program.
pub(crate) fn Fn(Program:&str) -> &str {
	let mut Rest = Program.trim_start();

	loop {
		if Rest.starts_with("//") {
			Rest = match Rest.find('\n') {
				Some(At) => Rest[At + 1..].trim_start(),

				None => "",
			};
		} else if Rest.starts_with("/*") {
			Rest = match Rest.find("*/") {
				Some(At) => Rest[At + 2..].trim_start(),

				None => Rest,
			};
		} else {
			break;
		}
	}

	Rest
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
