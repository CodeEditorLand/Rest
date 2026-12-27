//! # Rewrite::Shapes::Program::Boot::Boot_ResolveConfig

pub(crate) const Const:&str = Program!("Boot/ResolveConfig");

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

use crate::{Patch, Rewrite::Shapes::Program::Program};
