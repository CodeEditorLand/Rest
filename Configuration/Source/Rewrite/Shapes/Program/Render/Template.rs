//! # Rewrite::Shapes::Program::Render::Template

/// Substitute the matched source text for the template placeholder, and the
/// host invoke token for the active host template's `Invoke` binding.
///
/// The compiled program keeps its leading comment header (`// @ts-nocheck`
/// and the JSDoc block); that header is dropped first so an expression-shaped
/// program (`Icon/JoinShape`) splices as its bare expression and the anchor
/// matches the compiled module.
///
/// The substitution is AST-guided: only placeholder identifiers and literals
/// are replaced, through `Rewrite::Ast::Placeholder`, so a token that happens
/// to appear in ordinary template text is not rewritten by accident.
pub(crate) fn Fn(Program:&str, Anchor:&str) -> String {
	let Program = Strip_Header(Program);

	let Host_Invoke = Host_Invoke_Expression();

	Substitute(
		Program,
		&[
			(Placeholder_Token, Anchor),
			(Host_Invoke_Token, Host_Invoke.as_str()),
		],
	)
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
