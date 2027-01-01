//! # Plan::Pass: one pass, as the planner sees it

/// One pass, as the planner sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanPassRow {
	/// The pass this is.
	pub Identity: ID,

	/// The passes that must complete before this one.
	pub After: Set,

	/// The resources this pass reads.
	pub Reads: Set,

	/// The resources this pass writes.
	pub Writes: Set,
}

use super::{ID::PlanIDType as ID, Set::PlanSet as Set};
