//! # Rewrite::Shapes::Program::Boot::Boot

/// The `Boot` programs and shapes.
pub fn Fn() -> &'static [Step] { &Boot_Steps }

use Syntactic::TypeScript::{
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
};

use crate::{
	Rewrite::Shapes::Program::{
		Boot::Boot_Steps::Const as Boot_Steps,
		Contract::Step::Struct as Step,
	},
};

use Syntactic::Text::Patch as Patch;
