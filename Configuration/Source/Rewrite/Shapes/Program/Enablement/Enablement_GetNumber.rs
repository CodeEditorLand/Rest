//! # Rewrite::Shapes::Program::Enablement::Enablement_GetNumber

pub(crate) const Const:&str = Program!("Enablement/GetNumber");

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

use crate::{Rewrite::Shapes::Program::Program};

use Syntactic::Text::Patch as Patch;
