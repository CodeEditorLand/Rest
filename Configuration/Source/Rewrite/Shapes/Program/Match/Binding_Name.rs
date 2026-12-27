//! # Rewrite::Shapes::Program::Match::Binding_Name

/// The binding identifier of a simple declarator.
pub(crate) fn Fn<'s>(Pattern:&'s BindingPattern<'_>) -> Option<&'s str> {
	match Pattern {
		BindingPattern::BindingIdentifier(Ident) => Some(Ident.name.as_str()),

		_ => None,
	}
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
