//! # Reach::Explore::Topology::Reach: mark every node reachable from Seeds

/// Mark every node reachable from `Seeds` in `Edges`.
pub(in crate::Reach::Explore) fn Fn(
	Edges: &[Vec<usize>],

	Seeds: &[usize],
) -> Vec<bool> {
	let mut Seen = vec![false; Edges.len()];

	let mut Queue = VecDeque::new();

	for &Seed in Seeds {
		if !Seen[Seed] {
			Seen[Seed] = true;

			Queue.push_back(Seed);
		}
	}

	while let Some(Each) = Queue.pop_front() {
		for &To in &Edges[Each] {
			if !Seen[To] {
				Seen[To] = true;

				Queue.push_back(To);
			}
		}
	}

	Seen
}

use std::collections::VecDeque;
