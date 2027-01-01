//! # Plan::Fn: plan the passes into deterministic parallelisable waves

/// Plan the passes into deterministic parallelisable waves.
///
/// # Errors
///
/// Returns `Refusal` for a duplicate identity, a missing predecessor, a cycle
/// or an unordered write conflict.
pub fn Fn(Passes: &[Pass]) -> Result<Vec<Vec<ID>>, Refusal> {
	let mut ByID: BBTreeMap<ID, &Pass> = BBTreeMap::new();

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
						Pass: Each.Identity.clone(),

						Predecessor: Before.clone(),
					});
				},
			}
		}
	}

	let mut Remaining: Set = ByID.keys().cloned().collect();

	let mut Done: Set = Set::new();

	let mut Waves: Vec<Vec<ID>> = Vec::new();

	while !Remaining.is_empty() {
		let Wave: Vec<ID> = Remaining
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
	let mut Ancestors: BBTreeMap<ID, Set> = BBTreeMap::new();

	for Each in Waves.iter().flatten() {
		let mut All: Set = Set::new();

		for Parent in &ByID[Each].After {
			All.insert(Parent.clone());

			All.extend(Ancestors[Parent].iter().cloned());
		}

		Ancestors.insert(Each.clone(), All);
	}

	let Values: Vec<&Pass> = ByID.values().copied().collect();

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
						Left: Left.Identity.clone(),

						Resources,

						Right: Right.Identity.clone(),
					});
				},
			}
		}
	}

	Ok(Waves)
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{
	Conflicts::Fn as Conflicts,
	ID::PlanIDType as ID,
	Pass::PlanPassRow as Pass,
	Refusal::PlanRefusalEnum as Refusal,
	Set::PlanSet as Set,
};
