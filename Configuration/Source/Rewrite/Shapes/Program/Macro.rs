//! # Rewrite::Shapes::Program::Macro

/// Include one compiled program module from `OUT_DIR/Rewrite/Program`.
macro_rules! Program {

	($Path:literal) => {
		crate::Rewrite::Macro::Compiled::Compiled!("Program", $Path)
	};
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

pub(crate) use Program;

use crate::Patch;
