//! # Rewrite::Shapes::Program::Substitute::Loader_Base_URL_For: the loader base URL for one application path (from `Loader/BaseURL.ts`)

/// The loader base URL for one application path (from `Loader/BaseURL.ts`).
pub fn Fn(Application: &str) -> String {
	Render(
		&Live("Loader/BaseURL", Program!("Loader/BaseURL")),
		"",
		&[("__LAND_APPLICATION__", Application)],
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
