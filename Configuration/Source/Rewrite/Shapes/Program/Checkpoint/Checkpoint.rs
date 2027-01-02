//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint: the `Checkpoint` programs and shapes

/// The `Checkpoint` programs and shapes.
pub fn Fn() -> &'static [Step] { &Checkpoint_Steps }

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
	Checkpoint::Checkpoint_Steps::Const as Checkpoint_Steps,
	Contract::Step::ContractStepRow as Step,
};
