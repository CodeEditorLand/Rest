//! # Rewrite::Shapes::Program::Worker::Sequential_Loader_For

/// The sequential loader module for one import list (from
/// `Sequential/Loader.ts`).
pub fn Fn(Imports:&[String]) -> String {
	let List =
		serde_json::to_string(Imports).unwrap_or_else(|_| String::from("[]"));

	let Count = Imports.len().to_string();

	Render_Program(
		&Live("Sequential/Loader", Program!("Sequential/Loader")),
		"",
		&[("__LAND_IMPORTS__", &List), ("__LAND_COUNT__", &Count)],
	)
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
		Render::Render_Program::Fn as Render_Program,
	},
};
