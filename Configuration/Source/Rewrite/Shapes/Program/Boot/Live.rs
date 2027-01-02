//! # Rewrite::Shapes::Program::Boot::Live: read one compiled program from the live payload directory when a watch session wrote it there, else the embedded copy

/// Read one compiled program from the live payload directory when a watch
/// session wrote it there, else the embedded copy.
pub(crate) fn Fn(Path: &str, Embedded: &'static str) -> String {
	crate::Rewrite::Contract::Live_Compiled::Fn("Program", Path, Embedded)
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
