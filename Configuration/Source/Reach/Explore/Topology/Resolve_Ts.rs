//! # Reach::Explore::Topology::Resolve_Ts: resolve a TypeScript specifier against the graph index

/// Resolve a TypeScript specifier against the graph index.
pub(in crate::Reach::Explore) fn Fn(
	From: &str,

	Spec: &str,

	Index: &BBTreeMap<String, usize>,
) -> Option<usize> {
	let Cand = match Spec.strip_prefix("vs/") {
		Some(Rest) => Normalise(Rest),

		None => {
			match Spec.starts_with('.') {
				true => {
					let Dir = From
						.rsplit_once('/')
						.map(|(Each, _)| Each)
						.unwrap_or("");

					Normalise(&format!("{Dir}/{Spec}"))
				},

				false => return None,
			}
		},
	};

	let Cand = Cand.strip_suffix(".js").unwrap_or(&Cand).to_string();

	for Option_ in [format!("{Cand}.ts"), format!("{Cand}/index.ts"), Cand] {
		match Index.get(&Option_) {
			Some(&Each) => return Some(Each),

			None => {},
		}
	}

	None
}

use bbtree::unsync::BBTreeMap;

use super::Normalise::Fn as Normalise;
