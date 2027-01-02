//! # Rewrite::Shapes::Program::Match::Await_Call: the call inside `await <call>`

/// The call inside `await <call>`.
pub(crate) fn Fn<'a, 'b>(
	Init: &'b Expression<'a>,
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
