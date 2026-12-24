//! # Rewrite::Resource::Icon::Chain


/// The chain the current placement produces.
pub fn Fn() -> String { ChainFor(&Witness()) }

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Placement::Struct as Placement;
use crate::Rewrite::Contract::Witness::Fn as Witness;
use crate::Rewrite::Resource::Icon::ChainFor::Fn as ChainFor;
