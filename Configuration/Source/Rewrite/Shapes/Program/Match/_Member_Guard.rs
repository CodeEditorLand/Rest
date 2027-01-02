//! # Rewrite::Shapes::Program::Match::_Member_Guard: keep the otherwise unused `MemberExpression` import referenced

/// Keep the otherwise unused `MemberExpression` import referenced.
#[allow(dead_code)]
fn Fn(_Each: &MemberExpression<'_>) {}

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
