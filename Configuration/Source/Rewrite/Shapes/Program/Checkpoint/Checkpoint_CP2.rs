//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint_CP2

pub(crate) const Const:&str =
	Program!("Checkpoint/NativeWorkbenchEnvironmentService");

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

use crate::{Patch, Rewrite::Shapes::Program::Program};
