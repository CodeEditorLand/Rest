//! # Rewrite::Shapes::Program::Worker::Worker_URL_For

/// One worker entry URL for one application path and resolved entry (from
/// `Worker/URL.ts`).
pub fn Fn(Application:&str, Entry:&str) -> String {

	Render(
		&Live("Worker/URL", Program!("Worker/URL")),

		"",

		&[("__LAND_APPLICATION__", Application), ("__LAND_ENTRY__", Entry)],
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
		Render::Render::Fn as Render,
	},
};
