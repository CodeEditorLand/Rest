//! # Rewrite::Shapes::Program::Macro

/// Include one compiled program module from `OUT_DIR/Rewrite/Program`.
macro_rules! Program {
	($Path:literal) => {
		crate::Rewrite::Macro::Compiled::Compiled!("Program", $Path)
	};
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
pub(crate) use Program;

use crate::Patch;
