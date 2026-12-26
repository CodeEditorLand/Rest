//! # Rewrite::Shapes::Program::Configure::Drag

/// The `Drag` programs and shapes.
pub fn Fn() -> &'static [Step] { &Drag_Steps }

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
		Configure::Drag_Steps::Const as Drag_Steps,
		Contract::Step::Struct as Step,
	},
};
