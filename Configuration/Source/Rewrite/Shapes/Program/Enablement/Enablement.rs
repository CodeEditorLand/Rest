//! # Rewrite::Shapes::Program::Enablement::Enablement

/// The `Enablement` programs and shapes; the set is named `storage` in `Sets`
/// because its module is the storage service and it carries the overlay reads
/// too.
pub fn Fn() -> &'static [Step] { &Enablement_Steps }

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

use crate::{
	Patch,
	Rewrite::Shapes::Program::{
		Contract::Step::Struct as Step,
		Enablement::Enablement_Steps::Const as Enablement_Steps,
	},
};
