//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint

/// The `Checkpoint` programs and shapes.
pub fn Fn() -> &'static [Step] { &Checkpoint_Steps }

use oxc_allocator::Allocator;

use oxc_ast::ast::{
	ArrayPatternElement,
	BindingPattern,
	CallExpression,
	Expression,
	ExpressionStatement,
	MemberExpression,
	NewExpression,
	ObjectPattern,
	VariableDeclaration,
};

use oxc_ast_visit::{Visit, walk};

use oxc_span::SourceType;

use crate::{
	Patch,
	Rewrite::Shapes::Program::{
		Checkpoint::Checkpoint_Steps::Const as Checkpoint_Steps,
		Contract::Step::Struct as Step,
	},
};
