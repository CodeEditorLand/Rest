//! # Rewrite::Resource::Loader::ReplacementFor

/// The loader base URL, for one placement.
pub fn Fn(Placement:&Placement) -> String {
	crate::Rewrite::Shapes::Program::Substitute::Loader_Base_URL_For::Fn(
		Placement.Application,
	)
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, Expression, NewExpression};
use Syntactic::TypeScript::Traverse::{Visit, walk::walk_new_expression};
use Syntactic::TypeScript::Oxc::GetSpan;

use crate::{
	Patch,
	Rewrite::Contract::{
		Outcome::Enum as Outcome,
		Placement::Struct as Placement,
		Witness::Fn as Witness,
	},
};
