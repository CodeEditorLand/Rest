//! # Rewrite::Shapes::Program::Substitute::Icon_Chain_For

/// The icon URL rewrite chain for one placement (from `Icon/Chain.ts`).
pub fn Fn(
	Scheme:&str,

	Application:&str,

	Extension:&str,

	File_Scheme:&str,
) -> String {

	let Escape = |Each:&str| Each.replace('/', "\\/");

	let App_Escaped = Escape(Application.trim_start_matches('/'));

	let Scheme_Escaped = Escape(Scheme);

	let File_Escaped = Escape(File_Scheme);

	Render(
		&Live("Icon/Chain", Program!("Icon/Chain")),

		"",

		&[
			("__LAND_SCHEME__", Scheme_Escaped.as_str()),

			("__LAND_APP_ESCAPED__", App_Escaped.as_str()),

			("__LAND_APPLICATION__", Application),

			("__LAND_EXTENSION__", Extension),

			("__LAND_FILE_SCHEME__", File_Escaped.as_str()),
		],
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
