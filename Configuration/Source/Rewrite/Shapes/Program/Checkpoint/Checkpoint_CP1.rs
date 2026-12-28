//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint_CP1

pub(crate) const Const:&str =
	Program!("Checkpoint/ElectronIPCMainProcessService");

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

use crate::{Rewrite::Shapes::Program::Program};

use Syntactic::Text::Patch as Patch;
