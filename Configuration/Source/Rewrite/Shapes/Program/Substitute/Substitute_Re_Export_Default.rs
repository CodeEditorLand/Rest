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

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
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
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::SourceType;

use crate::{
	Patch,
	Rewrite::Shapes::Program::{
		Boot::Live::Fn as Live,
		Program,
		Render::Render_Program::Fn as Render_Program,
	},
};
