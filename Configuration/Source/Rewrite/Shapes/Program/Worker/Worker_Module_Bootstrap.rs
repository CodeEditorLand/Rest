//! # Rewrite::Shapes::Program::Worker::Worker_Module_Bootstrap

/// The module-worker bootstrap for one entry and script list (from
/// `Worker/ModuleBootstrap.ts`).
pub fn Fn(Entry:&str, Scripts:&[String]) -> String {

	let Lines = Script_Lines(
		&Live("Worker/ModuleImport", Program!("Worker/ModuleImport")),

		Entry,

		Scripts,
	);

	Fill_Scripts(
		&Live("Worker/ModuleBootstrap", Program!("Worker/ModuleBootstrap")),

		&Lines,
	)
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
		Render::{
			Fill_Scripts::Fn as Fill_Scripts,
			Script_Lines::Fn as Script_Lines,
		},
	},
};
