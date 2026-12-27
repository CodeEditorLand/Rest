//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint_PromiseAll

pub(crate) const Const:&str = Program!("Checkpoint/PromiseAll");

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

use crate::{Patch, Rewrite::Shapes::Program::Program};
