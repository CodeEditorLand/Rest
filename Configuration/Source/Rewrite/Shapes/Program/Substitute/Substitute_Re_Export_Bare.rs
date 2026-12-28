//! # Rewrite::Shapes::Program::Substitute::Substitute_Re_Export_Bare

/// One bare re-export statement (from `Substitute/ReExportBare.ts`).
pub fn Fn(Original:&str, Specifier:&str) -> String {

	Render_Program(
		&Live("Substitute/ReExportBare", Program!("Substitute/ReExportBare")),

		"",

		&[("__LAND_ORIGINAL__", Original), ("__LAND_SPECIFIER__", Specifier)],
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
