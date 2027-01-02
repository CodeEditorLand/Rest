//! # Rewrite::Shapes::Program::Configure::Configuration: the `Configuration` programs and shapes

/// The `Configuration` programs and shapes.
pub fn Fn() -> &'static [Step] { &Configuration_Steps }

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
	Configure::Configuration_Steps::Const as Configuration_Steps,
	Contract::Step::ContractStepRow as Step,
};
