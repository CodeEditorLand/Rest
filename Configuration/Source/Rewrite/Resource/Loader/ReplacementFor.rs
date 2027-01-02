//! # Rewrite::Resource::Loader::ReplacementFor: the loader base URL, for one placement

/// The loader base URL, for one placement.
pub fn Fn(Placement: &Placement) -> String {
	crate::Rewrite::Shapes::Program::Substitute::Loader_Base_URL_For::Fn(
		Placement.Application,
	)
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{Argument, Expression, NewExpression},
			GetSpan,
		},
		Traverse::{Visit, walk::walk_new_expression},
	},
};

use crate::Rewrite::Contract::{
	Outcome::ContractOutcomeEnumType as Outcome,
	Placement::ContractPlacementRow as Placement,
	Witness::Fn as Witness,
};
