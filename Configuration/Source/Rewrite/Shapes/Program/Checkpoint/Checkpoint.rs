//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint

/// The `Checkpoint` programs and shapes.
pub fn Fn() -> &'static [Step] { &Checkpoint_Steps }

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
		Checkpoint::Checkpoint_Steps::Const as Checkpoint_Steps,
		Contract::Step::Struct as Step,
	},
};

use Syntactic::Text::Patch as Patch;
