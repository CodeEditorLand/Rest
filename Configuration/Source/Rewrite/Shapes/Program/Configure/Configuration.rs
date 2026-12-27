//! # Rewrite::Shapes::Program::Configure::Configuration

/// The `Configuration` programs and shapes.
pub fn Fn() -> &'static [Step] { &Configuration_Steps }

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
		Configure::Configuration_Steps::Const as Configuration_Steps,
		Contract::Step::Struct as Step,
	},
};
