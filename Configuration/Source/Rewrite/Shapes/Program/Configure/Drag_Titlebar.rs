//! # Rewrite::Shapes::Program::Configure::Drag_Titlebar

pub(crate) const Const:&str = Program!("Drag/Titlebar");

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
