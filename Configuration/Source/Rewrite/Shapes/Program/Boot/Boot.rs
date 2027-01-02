//! # Rewrite::Shapes::Program::Boot::Boot: the `Boot` programs and shapes

/// The `Boot` programs and shapes.
pub fn Fn() -> &'static [Step] { &Boot_Steps }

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
	Boot::Boot_Steps::Const as Boot_Steps,
	Contract::Step::ContractStepRow as Step,
};
