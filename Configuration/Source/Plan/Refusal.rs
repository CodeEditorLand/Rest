//! # Plan::Refusal: why a set of passes could not be planned

/// Why a set of passes could not be planned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanRefusalEnum {
	/// Two passes share an identity.
	Duplicate(ID),

	/// An `After` edge names a pass that is not in the set.
	MissingPredecessor { Pass: ID, Predecessor: ID },

	/// The declared edges contain a cycle.
	Cycle(Vec<ID>),

	/// Two passes touch one resource in conflicting ways and nothing orders
	/// them.
	UnorderedConflict { Left: ID, Right: ID, Resources: Set },
}

use super::{ID::PlanIDType as ID, Set::PlanSet as Set};
