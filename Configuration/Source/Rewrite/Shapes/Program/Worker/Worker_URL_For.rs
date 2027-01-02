//! # Rewrite::Shapes::Program::Worker::Worker_URL_For: one worker entry URL for one application path and resolved entry (from `Worker/URL.ts`)

/// One worker entry URL for one application path and resolved entry (from
/// `Worker/URL.ts`).
pub fn Fn(Application: &str, Entry: &str) -> String {
	Render(
		&Live("Worker/URL", Program!("Worker/URL")),
		"",
		&[("__LAND_APPLICATION__", Application), ("__LAND_ENTRY__", Entry)],
	)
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
