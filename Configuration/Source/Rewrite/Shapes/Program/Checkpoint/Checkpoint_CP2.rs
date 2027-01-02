//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint_CP2: the `Checkpoint/NativeWorkbenchEnvironmentService` rewrite program

pub(crate) const Const: &str =
	Program!("Checkpoint/NativeWorkbenchEnvironmentService");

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

use crate::Rewrite::Shapes::Program::Program;
