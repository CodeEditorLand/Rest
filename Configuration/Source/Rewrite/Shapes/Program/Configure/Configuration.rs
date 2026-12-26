//! # Rewrite::Shapes::Program::Configure::Configuration

/// The `Configuration` programs and shapes.
pub fn Fn() -> &'static [Step] { &Configuration_Steps }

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
		Configure::Configuration_Steps::Const as Configuration_Steps,
		Contract::Step::Struct as Step,
	},
};
