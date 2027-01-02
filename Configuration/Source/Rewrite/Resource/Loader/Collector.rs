//! # Rewrite::Resource::Loader::Collector: collects the span of the first matching `new URL` argument

/// Collects the span of the first matching `new URL` argument.
pub(crate) struct LoaderCollectorRow<'a> {
	pub(super) Text: &'a str,

	pub(super) Found: Option<(usize, usize)>,
}

pub mod ImplVisit;

pub mod Match;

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
