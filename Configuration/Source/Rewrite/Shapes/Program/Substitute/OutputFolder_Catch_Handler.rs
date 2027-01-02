//! # Rewrite::Shapes::Program::Substitute::OutputFolder_Catch_Handler: the output-folder rejection handler (from `OutputFolder/Catch.ts`)

/// The output-folder rejection handler (from `OutputFolder/Catch.ts`).
pub fn Fn() -> String {
	Render(
		&Live("OutputFolder/Catch", Program!("OutputFolder/Catch")),
		"",
		&[("__LAND_UNDEFINED__", "undefined")],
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
