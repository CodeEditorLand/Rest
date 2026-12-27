//! # Rewrite::Shapes::Program::Boot::Apply_Boot

/// Apply the `Boot` programs to the loader's module, after the loader rewrite.
pub fn Fn(Text:&str) -> Effect {
	Effect::Of("boot", Sibling_Fn(Text, Boot_Marker, Boot()))
}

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
		Boot::Boot::Fn as Boot,
		Contract::Effect::Enum as Effect,
		Fn as Sibling_Fn,
		Marker::Boot_Marker::Const as Boot_Marker,
	},
};
