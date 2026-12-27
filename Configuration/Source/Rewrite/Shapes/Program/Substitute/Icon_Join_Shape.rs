//! # Rewrite::Shapes::Program::Substitute::Icon_Join_Shape

/// The icon rules join expression for one collection name (from
/// `Icon/JoinShape.ts`).
pub fn Fn(Subject:&str) -> String {
	Render(&Live("Icon/JoinShape", Program!("Icon/JoinShape")), Subject, &[])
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
		Boot::Live::Fn as Live,
		Program,
		Render::Render::Fn as Render,
	},
};
