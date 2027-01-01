//! # Reach::Explore::Measure::Top: the top entries of a count map

/// The top entries of a count map, as `key=value` joined by spaces.
pub(in crate::Reach::Explore) fn Fn(
	Map: &BBTreeMap<String, usize>,

	Limit: usize,
) -> String {
	let mut Item: Vec<(&String, &usize)> = Map.iter().collect();

	// BBTreeMap iteration is already key-ascending; the stable sort keeps that
	// key order for equal counts.
	Item.sort_by(|A, B| B.1.cmp(A.1));

	Item.into_iter()
		.take(Limit)
		.map(|(Key, Value)| format!("{Key}={Value}"))
		.collect::<Vec<_>>()
		.join(" ")
}

use bbtree::unsync::BBTreeMap;
