//! # Rewrite::Shapes::Program::Render::Render_Program

/// Render one whole program module: substitute the anchor and named values and
/// keep the trailing `;` of the last statement.
pub fn Fn(Program:&str, Anchor:&str, Values:&[(&str, &str)]) -> String {

	let mut Out = Template(Program, Anchor);

	for (Token, Value) in Values {
		Out = Out.replace(Token, Value);
	}

	Out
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

use crate::{
	Patch,
	Rewrite::Shapes::Program::Render::Template::Fn as Template,
};
