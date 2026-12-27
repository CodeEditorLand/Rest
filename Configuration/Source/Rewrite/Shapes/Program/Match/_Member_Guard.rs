//! # Rewrite::Shapes::Program::Match::_Member_Guard

/// Keep the otherwise unused `MemberExpression` import referenced.
#[allow(dead_code)]
fn Fn(_Each:&MemberExpression<'_>) {}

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
