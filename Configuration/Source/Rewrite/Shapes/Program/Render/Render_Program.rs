//! # Rewrite::Shapes::Program::Render::Render_Program


/// Render one whole program module: substitute the anchor and named values and
/// keep the trailing `;` of the last statement.
pub fn Fn(
	Program:&str,

	Anchor:&str,

	Values:&[(&str, &str)],
) -> String {
	let mut Out = Template(Program, Anchor);

	for (Token, Value) in Values {
		Out = Out.replace(Token, Value);
	}

	Out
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
use crate::Rewrite::Shapes::Program::Render::Template::Fn as Template;
