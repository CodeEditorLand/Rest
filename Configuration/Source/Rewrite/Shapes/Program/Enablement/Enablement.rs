//! # Rewrite::Shapes::Program::Enablement::Enablement: the `Enablement` programs and shapes; the set is named `storage` in `Sets` because its module is the storage service and it carries the overlay reads too

/// The `Enablement` programs and shapes; the set is named `storage` in `Sets`
/// because its module is the storage service and it carries the overlay reads
/// too.
pub fn Fn() -> &'static [Step] { &Enablement_Steps }

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{
				ArrayPatternElement,
				BindingPattern,
				CallExpression,
				Expression,
				ExpressionStatement,
				MemberExpression,
				NewExpression,
				ObjectPattern,
				VariableDeclaration,
			},
			SourceType,
		},
		Traverse::{Visit, walk},
	},
};

use crate::Rewrite::Shapes::Program::{
	Contract::Step::ContractStepRow as Step,
	Enablement::Enablement_Steps::Const as Enablement_Steps,
};
