//! # Plan: deterministic waves from declared effects
//!
//! ## Contract
//!
//! - `Fn::Fn(Passes: &[Pass::PlanPassRow]) -> Result<Vec<Vec<ID::PlanIDType>>,
//!   Refusal::PlanRefusalEnum>`: orders the passes into deterministic waves;
//!   every pass in a wave has all declared `After` predecessors in earlier
//!   waves.
//! - `MUST NOT` infer an order from resource disjointness; only declared
//!   `After` edges order passes (mechanism: `Ancestors` check).
//! - Refuses a duplicate identity as `Duplicate`, a missing predecessor as
//!   `MissingPredecessor`, a cycle as `Cycle`, and a write that overlaps
//!   another pass's read or write without a declared order as
//!   `UnorderedConflict` (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - A wave is not permission to mutate one arena concurrently: resource
//!   identities must alias conservatively, so two passes that write the same
//!   module are never in one wave.
//! - Read/write disjointness is necessary and not sufficient for semantic
//!   commutation; the planner does not prove commutation.
//!
//! Implementation detail: `Conflicts` names the overlapping resources, and
//! the `Ancestors` map decides whether an edge already orders a pair.
//!
//! Because: an order that is a consequence of effects can be checked instead
//! of remembered from array positions and comments.

/// A pass identity, as the caller spells it.
pub mod ID;

/// A set of identities or resources.
pub mod Set;

/// One pass, as the planner sees it.
pub mod Pass;

/// Why a set of passes could not be planned.
pub mod Refusal;

/// The resources two passes touch in a conflicting way.
pub mod Conflicts;

/// Plan the passes into deterministic parallelisable waves.
pub mod Fn;
