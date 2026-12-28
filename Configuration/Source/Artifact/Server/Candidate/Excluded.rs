//! # Artifact::Server::Candidate::Excluded: extensions this product does not ship

/// Extensions this product does not ship, read from the `BuiltIn` family.
pub fn Fn() -> Vec<String> {

	crate::Exclude::Family::Fn()
		.into_iter()
		.filter(|Each| Each.Identity == "BuiltIn")
		.flat_map(|Each| {
			Each.Patterns.iter().map(|Pattern| {
				Pattern.trim_start_matches("/extensions/").to_string()
			})
		})
		.collect()
}
