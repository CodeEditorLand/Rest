//! # Rewrite::Shapes::Program::Boot::Apply_Boot

/// Apply the `Boot` programs to the loader's module, after the loader rewrite.
pub fn Fn(Text:&str) -> Effect {

	Effect::Of("boot", Sibling_Fn(Text, Boot_Marker, Boot()))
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
		Boot::Boot::Fn as Boot,
		Contract::Effect::Enum as Effect,
		Fn as Sibling_Fn,
		Marker::Boot_Marker::Const as Boot_Marker,
	},
};
