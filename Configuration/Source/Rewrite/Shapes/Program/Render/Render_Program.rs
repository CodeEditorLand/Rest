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
	let Host_Invoke = Host_Invoke_Expression();

	let mut All:Vec<(&str, &str)> = Vec::with_capacity(Values.len() + 2);

	All.push((Placeholder_Token, Anchor));

	All.push((Host_Invoke_Token, Host_Invoke));

	All.extend_from_slice(Values);

	Substitute_Without_Header(Program, &All)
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

use crate::{
	Patch,
	Rewrite::{
		Ast::Placeholder::Fn_Without_Header as Substitute_Without_Header,
		Shapes::Program::{
			Contract::Placeholder::Const as Placeholder_Token,
			Marker::Host_Invoke_Token::Const as Host_Invoke_Token,
			Render::Host_Invoke_Expression::Fn as Host_Invoke_Expression,
		},
	},
};
