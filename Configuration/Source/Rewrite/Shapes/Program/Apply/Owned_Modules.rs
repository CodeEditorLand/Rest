//! # Rewrite::Shapes::Program::Apply::Owned_Modules

/// The tree-relative modules the program sets own (the one table `Apply`
/// reads), for a live watch to recompile from source before realising.
pub fn Fn() -> Vec<String> {
	Sets.iter().map(|(Suffix, ..)| format!("vs/{Suffix}")).collect()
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

use crate::{Patch, Rewrite::Shapes::Program::Contract::Sets::Const as Sets};
