//! # Rewrite::Resource::Loader::Replacement: the base URL the current placement produces

/// The base URL the current placement produces.
pub fn Fn() -> String { ReplacementFor(&Witness()) }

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

use crate::Rewrite::{
	Contract::{
		Outcome::ContractOutcomeEnumType as Outcome,
		Placement::ContractPlacementRow as Placement,
		Witness::Fn as Witness,
	},
	Resource::Loader::ReplacementFor::Fn as ReplacementFor,
};
