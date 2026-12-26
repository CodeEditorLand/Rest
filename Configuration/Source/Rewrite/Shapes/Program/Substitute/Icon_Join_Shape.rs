//! # Rewrite::Shapes::Program::Substitute::Icon_Join_Shape

/// The icon rules join expression for one collection name (from
/// `Icon/JoinShape.ts`).
pub fn Fn(Subject:&str) -> String {

	Render(&Live("Icon/JoinShape", Program!("Icon/JoinShape")), Subject, &[])
}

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
		Boot::Live::Fn as Live,
		Program,
		Render::Render::Fn as Render,
	},
};
