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
//! The retired pipeline order lived in array positions and comments - "this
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
/// A wave is not permission to mutate one arena concurrently: resource
/// identities must alias conservatively, so two passes that write the same
/// module are never in one wave.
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
