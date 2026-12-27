//! # Rewrite::Shapes::Program::Substitute::Loader_Base_URL_For

/// The loader base URL for one application path (from `Loader/BaseURL.ts`).
pub fn Fn(Application:&str) -> String {
	Render(
		&Live("Loader/BaseURL", Program!("Loader/BaseURL")),
		"",
		&[("__LAND_APPLICATION__", Application)],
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
		Render::Render::Fn as Render,
	},
};
