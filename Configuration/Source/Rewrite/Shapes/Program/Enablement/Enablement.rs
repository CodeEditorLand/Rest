//! # Rewrite::Shapes::Program::Enablement::Enablement

/// The `Enablement` programs and shapes; the set is named `storage` in `Sets`
/// because its module is the storage service and it carries the overlay reads
/// too.
pub fn Fn() -> &'static [Step] { &Enablement_Steps }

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

use crate::{
	Patch,
	Rewrite::Shapes::Program::{
		Contract::Step::Struct as Step,
		Enablement::Enablement_Steps::Const as Enablement_Steps,
	},
};
