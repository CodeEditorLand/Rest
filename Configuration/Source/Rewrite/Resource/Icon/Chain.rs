//! # Rewrite::Resource::Icon::Chain

/// The chain the current placement produces.
pub fn Fn() -> String { ChainFor(&Witness()) }

use crate::Rewrite::{
	Contract::{
		Outcome::Enum as Outcome,
		Placement::Struct as Placement,
		Witness::Fn as Witness,
	},
	Resource::Icon::ChainFor::Fn as ChainFor,
};
