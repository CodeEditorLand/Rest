//! # Rewrite::Shapes::Program::Match::_Member_Guard

/// Keep the otherwise unused `MemberExpression` import referenced.
#[allow(dead_code)]
fn Fn(_Each:&MemberExpression<'_>) {}

use Syntactic::TypeScript::{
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
};

use Syntactic::Text::Patch as Patch;
