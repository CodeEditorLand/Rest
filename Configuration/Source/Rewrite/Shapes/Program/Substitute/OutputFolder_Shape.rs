//! # Rewrite::Shapes::Program::Substitute::OutputFolder_Shape

/// The output-folder promise shape (from `OutputFolder/Shape.ts`).
pub fn Fn() -> String {

	Render(
		&Live("OutputFolder/Shape", Program!("OutputFolder/Shape")),

		"",

		&[("__LAND_UNDEFINED__", "undefined")],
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
		Render::Render::Fn as Render,
	},
};

use Syntactic::Text::Patch as Patch;
