//! # Reach::Explore::Measure::Stepwise: one greedy stepwise typed-hole exploration

/// One greedy stepwise typed-hole exploration from the initial covered set.
pub(in crate::Reach::Explore) fn Fn(
	Graph:&Graph,

	Initial:&[bool],

	Limit:usize,
) -> (usize, Vec<String>) {
	let Count = Graph.Files.len();

	let mut Covered = Initial.to_vec();

	let mut Lines:Vec<String> = Vec::new();

	let mut Steps = 0usize;

	let mut Cache:BBTreeMap<usize, Vec<bool>> = BBTreeMap::new();

	loop {
		let Remaining:Vec<usize> =
			(0..Count).filter(|Each| !Covered[*Each]).collect();

		if Remaining.is_empty() {
			break;
		}

		let mut Best = None;

		let mut Best_Gain = 0usize;

		for Each in Remaining {
			let Seen = Cache
				.entry(Each)
				.or_insert_with(|| Reach(&Graph.Edges, &[Each]));

			let Gain =
				(0..Count).filter(|At| Seen[*At] && !Covered[*At]).count();

			if Gain > Best_Gain {
				Best = Some(Each);

				Best_Gain = Gain;
			}
		}

		let Best = R!(Let_Some(Best, Best, {
			break;
		}));

		let Seen = Cache
			.remove(&Best)
			.unwrap_or_else(|| Reach(&Graph.Edges, &[Best]));

		let mut Closed = 0usize;

		for Each in 0..Count {
			if Seen[Each] && !Covered[Each] {
				Covered[Each] = true;

				Closed += 1;
			}
		}

		Steps += 1;

		if Lines.len() < Limit {
			let Total = Count_Seen(&Covered);

			let Inside:usize = (0..Count)
				.filter(|Each| Covered[*Each])
				.map(|Each| Graph.Holes[Each][0])
				.sum();

			let Node:usize = (0..Count)
				.filter(|Each| Covered[*Each])
				.map(|Each| Graph.Holes[Each][1])
				.sum();

			let Pkg:usize = (0..Count)
				.filter(|Each| Covered[*Each])
				.map(|Each| Graph.Holes[Each][2])
				.sum();

			Lines.push(format!(
				"step	{Steps}	seed={}	closed={Closed}	total={Total}	remaining={}	open_inside={Inside}	open_node={Node}	open_pkg={Pkg}	pct={:.1}",

				Graph.Files[Best],

				Count - Total,

				100.0 * Total as f64 / Count as f64
			));
		}
	}

	(Steps, Lines)
}

use bbtree::unsync::BBTreeMap;

use crate::Reach::Explore::Topology::Count_Seen::Fn as Count_Seen;
use crate::Reach::Explore::Topology::Graph::Struct as Graph;
use crate::Reach::Explore::Topology::Reach::Fn as Reach;
