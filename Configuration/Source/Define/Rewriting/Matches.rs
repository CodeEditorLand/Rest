//! # Define::Rewriting::Matches: whether a module specifier names a rule's source

/// Whether a module specifier names a rule's source.
pub(in crate::Define) fn Fn(Source: &str, Rule: &str) -> bool {
	if Rule.is_empty() {
		return false;
	}

	let Tail = Rule.trim_start_matches("./");

	Source == Rule || Source == Tail || Source.ends_with(&format!("/{Tail}"))
}
