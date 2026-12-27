//! # Rewrite::Shapes::Program::Substitute::OutputFolder_Catch_Handler

/// The output-folder rejection handler (from `OutputFolder/Catch.ts`).
pub fn Fn() -> String {
	Render(
		&Live("OutputFolder/Catch", Program!("OutputFolder/Catch")),
		"",
		&[("__LAND_UNDEFINED__", "undefined")],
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
		Render::Render::Fn as Render,
	},
};
