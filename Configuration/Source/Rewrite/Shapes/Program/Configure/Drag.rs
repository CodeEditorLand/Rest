//! # Rewrite::Shapes::Program::Configure::Drag

/// The `Drag` programs and shapes.
pub fn Fn() -> &'static [Step] { &Drag_Steps }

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
		Configure::Drag_Steps::Const as Drag_Steps,
		Contract::Step::Struct as Step,
	},
};
