//! # Rewrite::Shapes::Program::Configure::Configuration

/// The `Configuration` programs and shapes.
pub fn Fn() -> &'static [Step] { &Configuration_Steps }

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
		Configure::Configuration_Steps::Const as Configuration_Steps,
		Contract::Step::Struct as Step,
	},
};

use Syntactic::Text::Patch as Patch;
