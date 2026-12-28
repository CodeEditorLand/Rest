//! # Rewrite::Shapes::Program::Configure::Drag

/// The `Drag` programs and shapes.
pub fn Fn() -> &'static [Step] { &Drag_Steps }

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
		Configure::Drag_Steps::Const as Drag_Steps,
		Contract::Step::Struct as Step,
	},
};

use Syntactic::Text::Patch as Patch;
