//! # Plan: deterministic waves from declared effects
//!
//! ## Contract
//!
//! - `Fn(Passes: &[Pass]) -> Result<Vec<Vec<ID>>, Refusal>`: orders the passes
//!   into deterministic waves; every pass in a wave has all declared `After`
//!   predecessors in earlier waves.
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

use bbtree::unsync::{BBTreeMap, BBTreeSet};

/// A pass identity, as the caller spells it.
pub type ID = String;

/// A set of identities or resources.
pub type Set = BBTreeSet<ID>;

/// One pass, as the planner sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass {

	/// The pass this is.
	pub Identity:ID,

	/// The passes that must complete before this one.
	pub After:Set,

	/// The resources this pass reads.
	pub Reads:Set,

	/// The resources this pass writes.
	pub Writes:Set,
}

/// Why a set of passes could not be planned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {

	/// Two passes share an identity.
	Duplicate(ID),

	/// An `After` edge names a pass that is not in the set.
	MissingPredecessor { Pass:ID, Predecessor:ID },

	/// The declared edges contain a cycle.
	Cycle(Vec<ID>),

	/// Two passes touch one resource in conflicting ways and nothing orders
	/// them.
	UnorderedConflict { Left:ID, Right:ID, Resources:Set },
}

/// The resources two passes touch in a conflicting way.
fn Conflicts(A:&Pass, B:&Pass) -> Set {

	let mut Out:Set = Set::new();

	for Resource in A.Writes.iter() {
		if B.Reads.contains(Resource) || B.Writes.contains(Resource) {
			Out.insert(Resource.clone());
		}
	}

	for Resource in B.Writes.iter() {
		if A.Reads.contains(Resource) {
			Out.insert(Resource.clone());
		}
	}

	Out
}

/// Plan the passes into deterministic parallelisable waves.
///
/// # Errors
///
/// Returns `Refusal` for a duplicate identity, a missing predecessor, a cycle
/// or an unordered write conflict.
pub fn Fn(Passes:&[Pass]) -> Result<Vec<Vec<ID>>, Refusal> {

	let mut ByID:BBTreeMap<ID, &Pass> = BBTreeMap::new();

	for Each in Passes {
		match ByID.insert(Each.Identity.clone(), Each) {
			Some(_) => {
				return Err(Refusal::Duplicate(Each.Identity.clone()));
			},

			None => {},
		}
	}

	for Each in ByID.values() {
		for Before in &Each.After {
			match ByID.contains_key(Before) {
				true => {},

				false => {
					return Err(Refusal::MissingPredecessor {
						Pass:Each.Identity.clone(),

						Predecessor:Before.clone(),
					});
				},
			}
		}
	}

	let mut Remaining:Set = ByID.keys().cloned().collect();

	let mut Done:Set = Set::new();

	let mut Waves:Vec<Vec<ID>> = Vec::new();

	while !Remaining.is_empty() {
		let Wave:Vec<ID> = Remaining
			.iter()
			.filter(|Each| {
				ByID[*Each].After.iter().all(|Item| Done.contains(Item))
			})
			.cloned()
			.collect();

		match Wave.is_empty() {
			true => {
				return Err(Refusal::Cycle(Remaining.into_iter().collect()));
			},

			false => {},
		}

		for Each in &Wave {
			Remaining.remove(Each);

			Done.insert(Each.clone());
		}

		Waves.push(Wave);
	}

	// Transitive predecessors, computed in wave order, so an edge that
	// already orders a pair is not reported as a conflict.
	let mut Ancestors:BBTreeMap<ID, Set> = BBTreeMap::new();

	for Each in Waves.iter().flatten() {
		let mut All:Set = Set::new();

		for Parent in &ByID[Each].After {
			All.insert(Parent.clone());

			All.extend(Ancestors[Parent].iter().cloned());
		}

		Ancestors.insert(Each.clone(), All);
	}

	let Values:Vec<&Pass> = ByID.values().copied().collect();

	for (Index, Left) in Values.iter().enumerate() {
		for Right in &Values[Index + 1..] {
			match Ancestors[&Left.Identity].contains(&Right.Identity)

				|| Ancestors[&Right.Identity].contains(&Left.Identity)

			{
				true => {
					continue;
				},

				false => {},
			}

			let Resources = Conflicts(Left, Right);

			match Resources.is_empty() {
				true => {},

				false => {
					return Err(Refusal::UnorderedConflict {
						Left:Left.Identity.clone(),

						Resources,

						Right:Right.Identity.clone(),
					});
				},
			}
		}
	}

	Ok(Waves)
}
