//! # Rewrite::Shapes::Program::Enablement::Enablement_Get

pub(crate) const Const:&str = Program!("Enablement/Get");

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

use crate::{Patch, Rewrite::Shapes::Program::Program};
