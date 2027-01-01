//! # Plan::Conflicts: the resources two passes touch in a conflicting way

/// The resources two passes touch in a conflicting way.
pub fn Fn(A: &Pass, B: &Pass) -> Set {
	let mut Out: Set = Set::new();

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

use super::{Pass::PlanPassRow as Pass, Set::PlanSet as Set};
