//! # Rewrite::Shapes::Program::Substitute::Icon_Join_Shape: the icon rules join expression for one collection name (from `Icon/JoinShape.ts`)

/// The icon rules join expression for one collection name (from
/// `Icon/JoinShape.ts`).
pub fn Fn(Subject: &str) -> String {
	Render(&Live("Icon/JoinShape", Program!("Icon/JoinShape")), Subject, &[])
}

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

use crate::Rewrite::Shapes::Program::{
	Boot::Live::Fn as Live,
	Program,
	Render::Render::Fn as Render,
};
