//! # Rewrite::Shapes::Program::Macro: include one compiled program module from `OUT_DIR/Rewrite/Program`

/// Include one compiled program module from `OUT_DIR/Rewrite/Program`.
macro_rules! Program {
	($Path:literal) => {
		crate::Rewrite::Macro::Compiled::Compiled!("Program", $Path)
	};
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
pub(crate) use Program;
