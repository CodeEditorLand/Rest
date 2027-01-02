//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint_CP1: the `Checkpoint/ElectronIPCMainProcessService` rewrite program

pub(crate) const Const: &str =
	Program!("Checkpoint/ElectronIPCMainProcessService");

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
