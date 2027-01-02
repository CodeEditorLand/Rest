//! # Rewrite::Shapes::Program::Configure::Drag: the `Drag` programs and shapes

/// The `Drag` programs and shapes.
pub fn Fn() -> &'static [Step] { &Drag_Steps }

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
	Configure::Drag_Steps::Const as Drag_Steps,
	Contract::Step::ContractStepRow as Step,
};
