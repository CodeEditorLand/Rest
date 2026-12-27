//! # Rewrite::Shapes::Program::Boot::Live

/// Read one compiled program from the live payload directory when a watch
/// session wrote it there, else the embedded copy.
pub(crate) fn Fn(Path:&str, Embedded:&'static str) -> String {
	crate::Rewrite::Contract::Live_Compiled::Fn("Program", Path, Embedded)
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

use crate::Patch;
