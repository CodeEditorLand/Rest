//! # Rewrite::Resource::Icon::ChainFor: the chain that rewrites scheme URLs, for one placement

/// The chain that rewrites scheme URLs, for one placement.
pub fn Fn(Placement: &Placement) -> String {
	crate::Rewrite::Shapes::Program::Substitute::Icon_Chain_For::Fn(
		Placement.Scheme,
		Placement.Application,
		Placement.Extension,
		Placement.FileScheme,
	)
}

use crate::Rewrite::Contract::{
	Outcome::ContractOutcomeEnumType as Outcome,
	Placement::ContractPlacementRow as Placement,
	Witness::Fn as Witness,
};
