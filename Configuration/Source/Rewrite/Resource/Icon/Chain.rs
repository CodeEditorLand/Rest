//! # Rewrite::Resource::Icon::Chain: the chain the current placement produces

/// The chain the current placement produces.
pub fn Fn() -> String { ChainFor(&Witness()) }

use crate::Rewrite::{
	Contract::{
		Outcome::ContractOutcomeEnumType as Outcome,
		Placement::ContractPlacementRow as Placement,
		Witness::Fn as Witness,
	},
	Resource::Icon::ChainFor::Fn as ChainFor,
};
