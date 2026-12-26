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

use oxc_allocator::Allocator;

use oxc_ast::ast::{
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

use oxc_ast_visit::{Visit, walk};

use oxc_span::SourceType;

use crate::{
	Patch,
	Rewrite::Shapes::Program::{
		Boot::Live::Fn as Live,
		Program,
		Render::Render_Program::Fn as Render_Program,
	},
};
