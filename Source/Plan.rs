//! # Plan: deterministic waves from declared effects
//!
//! ## What this is
//!
//! A pass is an identity, the passes it must follow, the resources it reads
//! and the resources it writes. `Fn` orders the set into waves: every pass in
//! a wave may run beside its neighbours, and a wave boundary is a dependency
//! the caller declared.
//!
//! ## Why it exists
//!
//! Output's pipeline order lived in array positions and comments - "this
//! transform must run after that one" was prose beside the registration. An
//! order that is a consequence of effects can be checked instead of
//! remembered, and a write conflict that nobody ordered is refused rather
//! than resolved by whichever file was read first.
//!
//! ## What it refuses
//!
//! - A duplicate identity: two passes with one name cannot both be scheduled.
//! - A missing predecessor: an edge to a pass that is not in the set is a typo,
//!   not an external dependency.
//! - A cycle: there is no first wave.
//! - An unordered conflict: a write that overlaps another pass's read or write,
//!   with no declared order between them, is a refusal. Read/write disjointness
//!   is necessary and not sufficient for semantic commutation, so the planner
//!   does not infer order from it.
//!
//! Implementation detail: `Conflicts` names the overlapping resources, and
//! `Ancestors` decides whether an edge already orders a pair.

use std::collections::{BTreeMap, BTreeSet};

/// A pass identity, as the caller spells it.
pub type Id = String;

/// A set of identities or resources.
pub type Set = BTreeSet<Id>;

/// One pass, as the planner sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass {
	/// The pass this is.
	pub Identity:Id,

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
	Duplicate(Id),

	/// An `After` edge names a pass that is not in the set.
	MissingPredecessor { Pass:Id, Predecessor:Id },

	/// The declared edges contain a cycle.
	Cycle(Vec<Id>),

	/// Two passes touch one resource in conflicting ways and nothing orders
	/// them.
	UnorderedConflict { Left:Id, Right:Id, Resources:Set },
}

/// The resources two passes touch in a conflicting way.
fn Conflicts(A:&Pass, B:&Pass) -> Set {
	A.Writes
		.intersection(&B.Reads)
		.chain(A.Writes.intersection(&B.Writes))
		.chain(B.Writes.intersection(&A.Reads))
		.cloned()
		.collect()
}

/// Plan the passes into deterministic parallelisable waves.
///
/// A wave is not permission to mutate one arena concurrently: resource
/// identities must alias conservatively, so two passes that write the same
/// module are never in one wave.
pub fn Fn(Passes:&[Pass]) -> Result<Vec<Vec<Id>>, Refusal> {
	let mut ById:BTreeMap<Id, &Pass> = BTreeMap::new();

	for Each in Passes {
		match ById.insert(Each.Identity.clone(), Each) {
			Some(_) => {
				return Err(Refusal::Duplicate(Each.Identity.clone()));
			},

			None => {},
		}
	}

	for Each in ById.values() {
		for Before in &Each.After {
			match ById.contains_key(Before) {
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

	let mut Remaining:Set = ById.keys().cloned().collect();

	let mut Done:Set = Set::new();

	let mut Waves:Vec<Vec<Id>> = Vec::new();

	while !Remaining.is_empty() {
		let Wave:Vec<Id> = Remaining
			.iter()
			.filter(|Each| ById[*Each].After.is_subset(&Done))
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
	let mut Ancestors:BTreeMap<Id, Set> = BTreeMap::new();

	for Each in Waves.iter().flatten() {
		let mut All:Set = Set::new();

		for Parent in &ById[Each].After {
			All.insert(Parent.clone());

			All.extend(Ancestors[Parent].iter().cloned());
		}

		Ancestors.insert(Each.clone(), All);
	}

	let Values:Vec<&Pass> = ById.values().copied().collect();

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

						Right:Right.Identity.clone(),

						Resources,
					});
				},
			}
		}
	}

	Ok(Waves)
}
