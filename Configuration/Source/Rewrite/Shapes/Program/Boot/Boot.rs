//! # Rewrite::Shapes::Program::Boot::Boot

/// The `Boot` programs and shapes.
pub fn Fn() -> &'static [Step] { &Boot_Steps }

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
		Boot::Boot_Steps::Const as Boot_Steps,
		Contract::Step::Struct as Step,
	},
};
