//! # Rewrite::Shapes::Program::Substitute::Icon_Chain_For

/// The icon URL rewrite chain for one placement (from `Icon/Chain.ts`).
///
/// The placement values are passed raw. `Rewrite::Ast::Placeholder` escapes a
/// value for the literal context it lands in: regex patterns get regex
/// metacharacters and `/` escaped, string literals get string escaping.
pub fn Fn(
	Scheme:&str,

	Application:&str,

	Extension:&str,

	File_Scheme:&str,
) -> String {
	let App = Application.trim_start_matches('/');

	Render(
		&Live("Icon/Chain", Program!("Icon/Chain")),
		"",
		&[
			("__LAND_SCHEME__", Scheme),
			("__LAND_APP_ESCAPED__", App),
			("__LAND_APPLICATION__", Application),
			("__LAND_EXTENSION__", Extension),
			("__LAND_FILE_SCHEME__", File_Scheme),
		],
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
