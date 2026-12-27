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
	let Host_Invoke = Host_Invoke_Expression();

	Substitute_Without_Header(
		Program,
		&[(Placeholder_Token, Anchor), (Host_Invoke_Token, Host_Invoke)],
	)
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
