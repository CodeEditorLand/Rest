//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint

/// The `Checkpoint` programs and shapes.
pub fn Fn() -> &'static [Step] { &Checkpoint_Steps }

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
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
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::SourceType;

use crate::{
	Patch,
	Rewrite::Shapes::Program::{
		Checkpoint::Checkpoint_Steps::Const as Checkpoint_Steps,
		Contract::Step::Struct as Step,
	},
};
