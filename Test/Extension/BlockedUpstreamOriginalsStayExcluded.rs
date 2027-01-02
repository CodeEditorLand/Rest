//! # Test::Extension::BlockedUpstreamOriginalsStayExcluded: product exclusions that remain blocked stay excluded: the bundled `copilot` extension, the remote `tunnel-forwarding` built-in and upstream test-only extensions

/// Product exclusions that remain blocked stay excluded from the product tree:
/// the bundled `copilot` extension whose dependency closure is not installed,
/// the remote `tunnel-forwarding` built-in whose tunnel service, CLI and
/// GitHub credentials are not shipped, and the upstream test-only extensions
/// (which belong to an opt-in test build, never the product tree). Every
/// omission is a typed `Exclude::BuiltIn` decision; the restored `github`
/// and `microsoft-authentication` built-ins are no longer in this set.
#[test]
pub fn Fn() {
	let Families = LibraryRest::Exclude::Family::Fn();

	let BuiltIn = Families
		.iter()
		.find(|Each| Each.Identity == "BuiltIn")
		.expect("BuiltIn family");

	for Name in [
		"copilot",
		"tunnel-forwarding",
		"vscode-api-tests",
		"vscode-colorize-tests",
		"vscode-colorize-perf-tests",
	] {
		let Pattern = format!("/extensions/{Name}");

		assert!(
			BuiltIn.Patterns.contains(&Pattern.as_str()),
			"{Name} stays excluded until its dependency/policy blocker is resolved"
		);
	}

	assert!(
		!BuiltIn.Patterns.contains(&"/extensions/microsoft-authentication"),
		"microsoft-authentication ships with its pinned Azure MSAL closure"
	);

	// `media-preview` was a stale exclusion: the pinned upstream extensions
	// tree has no such directory (pdf-preview/mermaid ship their own bundles).
	assert!(
		!BuiltIn.Patterns.contains(&"/extensions/media-preview"),
		"the stale media-preview exclusion must not mask a real extension"
	);

	// Every remaining BuiltIn exclusion names a real upstream directory or a
	// known test-only extension, so a typo cannot silently hide a built-in.
	let Paths = LibraryRest::Layout::Default::Fn::Fn();

	let Root = std::path::Path::new(Paths.Dependency).join(Paths.Extension);

	let Unknown: Vec<&str> = BuiltIn
		.Patterns
		.iter()
		.copied()
		.filter(|Pattern| {
			Pattern
				.strip_prefix("/extensions/")
				.is_some_and(|Name| !Root.join(Name).is_dir())
		})
		.collect();

	assert!(
		Unknown.is_empty(),
		"BuiltIn exclusions name directories absent from the pinned upstream tree: {Unknown:?}"
	);
}
