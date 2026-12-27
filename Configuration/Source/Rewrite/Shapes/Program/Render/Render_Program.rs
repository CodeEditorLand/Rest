//! # Rewrite::Shapes::Program::Render::Render_Program

/// Render one whole program module: substitute the anchor and named values and
/// keep the trailing `;` of the last statement.
///
/// Placeholder substitution is AST-guided through `Rewrite::Ast::Placeholder`:
/// the anchor and host-invoke placeholders and every named value are replaced
/// in identifier positions, inside string/template literals and inside regex
/// patterns (with the escaping that literal context needs). Every other byte
/// of the compiled template is preserved.
pub fn Fn(Program:&str, Anchor:&str, Values:&[(&str, &str)]) -> String {
	let Program = Strip_Header(Program);

	let Host_Invoke = Host_Invoke_Expression();

	let mut All:Vec<(&str, &str)> = Vec::with_capacity(Values.len() + 2);

	All.push((Placeholder_Token, Anchor));

	All.push((Host_Invoke_Token, Host_Invoke.as_str()));

	All.extend_from_slice(Values);

	Substitute(Program, &All)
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
	Rewrite::{
		Ast::Placeholder::Fn as Substitute,
		Shapes::Program::{
			Contract::Placeholder::Const as Placeholder_Token,
			Marker::Host_Invoke_Token::Const as Host_Invoke_Token,
			Render::{
				Host_Invoke_Expression::Fn as Host_Invoke_Expression,
				Strip_Header::Fn as Strip_Header,
			},
		},
	},
};
