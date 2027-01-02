//! # Rewrite::Shapes::Program::Substitute::Icon_Chain_For: the icon URL rewrite chain for one placement (from `Icon/Chain.ts`)

/// The icon URL rewrite chain for one placement (from `Icon/Chain.ts`).
///
/// The placement values are passed raw. `Rewrite::Ast::Placeholder` escapes a
/// value for the literal context it lands in: regex patterns get regex
/// metacharacters and `/` escaped, string literals get string escaping.
pub fn Fn(
	Scheme: &str,

	Application: &str,

	Extension: &str,

	File_Scheme: &str,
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

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{
				ArrayPatternElement,
				BindingPattern,
				CallExpression,
				Expression,
				ExpressionStatement,
				MemberExpression,
				NewExpression,
				ObjectPattern,
				VariableDeclaration,
			},
			SourceType,
		},
		Traverse::{Visit, walk},
	},
};

use crate::Rewrite::Shapes::Program::{
	Boot::Live::Fn as Live,
	Program,
	Render::Render::Fn as Render,
};
