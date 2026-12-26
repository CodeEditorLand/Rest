//! # Rewrite::Shapes::Program::Substitute::OutputFolder_Catch_Handler

/// The output-folder rejection handler (from `OutputFolder/Catch.ts`).
pub fn Fn() -> String {

	Render(
		&Live("OutputFolder/Catch", Program!("OutputFolder/Catch")),

		"",

		&[("__LAND_UNDEFINED__", "undefined")],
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
		Render::Render::Fn as Render,
	},
};
