//! # Rewrite::Resource::Loader::ReplacementFor

/// The loader base URL, for one placement.
pub fn Fn(Placement:&Placement) -> String {

	crate::Rewrite::Shapes::Program::Substitute::Loader_Base_URL_For::Fn(
		Placement.Application,
	)
}

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{Argument, Expression, NewExpression},
		GetSpan,
	},
	Traverse::{Visit, walk::walk_new_expression},
};

use crate::{
	Rewrite::Contract::{
		Outcome::Enum as Outcome,
		Placement::Struct as Placement,
		Witness::Fn as Witness,
	},
};

use Syntactic::Text::Patch as Patch;
