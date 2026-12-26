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

use crate::Patch;
