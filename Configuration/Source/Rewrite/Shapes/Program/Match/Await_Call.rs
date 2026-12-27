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

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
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
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::SourceType;

use crate::Patch;
