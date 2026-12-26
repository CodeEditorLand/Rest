//! # Rewrite::Shapes::Program::Apply::Owned_Modules

/// The tree-relative modules the program sets own (the one table `Apply`
/// reads), for a live watch to recompile from source before realising.
pub fn Fn() -> Vec<String> {

	Sets.iter().map(|(Suffix, ..)| format!("vs/{Suffix}")).collect()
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

use crate::{Patch, Rewrite::Shapes::Program::Contract::Sets::Const as Sets};
