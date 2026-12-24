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
