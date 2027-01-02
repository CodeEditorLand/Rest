//! # Rewrite::Shapes::Program::Worker::Worker_Classic_Import_Program: worker classic import program

pub(crate) const Const: &str = Program!("Worker/ClassicImport");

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

use crate::Rewrite::Shapes::Program::Program;
