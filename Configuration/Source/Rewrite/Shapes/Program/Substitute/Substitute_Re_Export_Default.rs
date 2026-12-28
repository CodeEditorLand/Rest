//! # Rewrite::Shapes::Program::Substitute::Substitute_Re_Export_Default

/// The default re-export statement (from `Substitute/ReExportDefault.ts`).
pub fn Fn(Specifier:&str) -> String {

	Render_Program(
		&Live(
			"Substitute/ReExportDefault",

			Program!("Substitute/ReExportDefault"),
		),

		"",

		&[("__LAND_SPECIFIER__", Specifier)],
	)
}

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

use crate::{
	Rewrite::Shapes::Program::{
		Boot::Live::Fn as Live,
		Program,
		Render::Render_Program::Fn as Render_Program,
	},
};

use Syntactic::Text::Patch as Patch;
