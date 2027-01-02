//! # Rewrite::Shapes::Program::Substitute::Substitute_Re_Export_Alias: one aliased re-export statement (from `Substitute/ReExportAlias.ts`)

/// One aliased re-export statement (from `Substitute/ReExportAlias.ts`).
pub fn Fn(Replacement: &str, Original: &str, Specifier: &str) -> String {
	Render_Program(
		&Live("Substitute/ReExportAlias", Program!("Substitute/ReExportAlias")),
		"",
		&[
			("__LAND_REPLACEMENT__", Replacement),
			("__LAND_ORIGINAL__", Original),
			("__LAND_SPECIFIER__", Specifier),
		],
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
	Render::Render_Program::Fn as Render_Program,
};
