//! # Rewrite::Shapes::Program::Match::Await_Call

/// The call inside `await <call>`.
pub(crate) fn Fn<'a, 'b>(
	Init:&'b Expression<'a>,
) -> Option<&'b CallExpression<'a>> {

	match Init {
		Expression::AwaitExpression(Await) => {
			match &Await.argument {
				Expression::CallExpression(Call) => Some(Call),

				_ => None,
			}
		},

		_ => None,
	}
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
