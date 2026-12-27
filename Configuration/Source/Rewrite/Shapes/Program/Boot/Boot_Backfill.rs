//! # Rewrite::Shapes::Program::Boot::Boot_Backfill

pub(crate) const Const:&str = Program!("Boot/Backfill");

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
