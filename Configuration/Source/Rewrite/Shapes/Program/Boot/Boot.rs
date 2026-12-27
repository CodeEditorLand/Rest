//! # Rewrite::Shapes::Program::Boot::Boot

/// The `Boot` programs and shapes.
pub fn Fn() -> &'static [Step] { &Boot_Steps }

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
		Boot::Boot_Steps::Const as Boot_Steps,
		Contract::Step::Struct as Step,
	},
};
