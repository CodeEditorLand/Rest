//! # Reach::Explore::Measure::Source_Sccs: Kosaraju's SCCs, iterative

/// Kosaraju's SCCs, iterative; returns the SCC count and the source SCCs
/// (components with no incoming edge from another component).
pub(in crate::Reach::Explore) fn Fn(
	Edges: &[Vec<usize>],
) -> (usize, Vec<Vec<usize>>) {
	let Count = Edges.len();

	let mut Reverse: Vec<Vec<usize>> = vec![Vec::new(); Count];

	for (From, To) in Edges.iter().enumerate() {
		for &Each in To {
			Reverse[Each].push(From);
		}
	}

	let mut Seen = vec![false; Count];

	let mut Order: Vec<usize> = Vec::with_capacity(Count);

	for Start in 0..Count {
		if Seen[Start] {
			continue;
		}

		Seen[Start] = true;

		let mut Stack: Vec<(usize, usize)> = vec![(Start, 0)];

		while let Some((Each, At)) = Stack.last_mut() {
			let Each = *Each;

			if *At < Edges[Each].len() {
				let Next = Edges[Each][*At];

				*At += 1;

				if !Seen[Next] {
					Seen[Next] = true;

					Stack.push((Next, 0));
				}
			} else {
				Stack.pop();

				Order.push(Each);
			}
		}
	}

	let mut Component = vec![usize::MAX; Count];

	let mut Components: Vec<Vec<usize>> = Vec::new();

	for &Start in Order.iter().rev() {
		if Component[Start] != usize::MAX {
			continue;
		}

		let ID = Components.len();

		let mut Members: Vec<usize> = Vec::new();

		let mut Stack: Vec<usize> = vec![Start];

		Component[Start] = ID;

		while let Some(Each) = Stack.pop() {
			Members.push(Each);

			for &From in &Reverse[Each] {
				if Component[From] == usize::MAX {
					Component[From] = ID;

					Stack.push(From);
				}
			}
		}

		Components.push(Members);
	}

	let mut Incoming = vec![0usize; Components.len()];

	for (From, To) in Edges.iter().enumerate() {
		for &Each in To {
			if Component[From] != Component[Each] {
				Incoming[Component[Each]] += 1;
			}
		}
	}

	let Scc_Count = Components.len();

	let mut Sources: Vec<Vec<usize>> = Components
		.into_iter()
		.enumerate()
		.filter(|(ID, _)| Incoming[*ID] == 0)
		.map(|(_, Members)| Members)
		.collect();

	for Members in &mut Sources {
		Members.sort_unstable();
	}

	Sources
		.sort_by_key(|Members| Members.first().copied().unwrap_or(usize::MAX));

	(Scc_Count, Sources)
}
