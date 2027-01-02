//! # Test::Exclude::BuiltIn: the typed built-in decisions are the one source of the `BuiltIn` exclusion family: every omitted directory exists upstream and carries a capability and reason

/// The typed built-in decisions are the one source of the `BuiltIn` exclusion
/// family: every omitted directory exists upstream, carries a non-empty
/// capability and reason, is excluded exactly once, and the test-only
/// decisions match the shared `TestOnlyExtensions` policy (which names only
/// upstream test-harness directories).
#[test]
pub fn Fn() {
	let Paths = Layout::Default::Fn::Fn();

	let Root = std::path::Path::new(&Paths.Dependency).join(Paths.Extension);

	let Entries = Exclude::BuiltIn::Entries;

	assert_eq!(
		Exclude::BuiltIn::Patterns.len(),
		Entries.len(),
		"one exclusion pattern per decision"
	);

	let Family = Exclude::Family::Fn()
		.into_iter()
		.find(|Each| Each.Identity == "BuiltIn")
		.expect("BuiltIn family");

	assert_eq!(Family.Patterns, Exclude::BuiltIn::Patterns);

	let Excluded = Excluded();

	assert_eq!(Excluded.len(), Entries.len());

	let mut Seen: Vec<&str> = Vec::new();

	for Entry in Entries {
		assert!(
			!Seen.contains(&Entry.Directory),
			"duplicate decision for {}",
			Entry.Directory
		);

		Seen.push(Entry.Directory);

		assert!(
			Root.join(Entry.Directory).is_dir(),
			"{} must exist in the pinned upstream extensions tree",
			Entry.Directory
		);

		assert!(
			!Entry.Capability.is_empty(),
			"{} must name the capability it withholds",
			Entry.Directory
		);

		assert!(
			!Entry.Reason.is_empty(),
			"{} must name the reason for its decision",
			Entry.Directory
		);

		let Pattern = format!("/extensions/{}", Entry.Directory);

		assert_eq!(
			Exclude::BuiltIn::Patterns
				.iter()
				.filter(|Each| **Each == Pattern.as_str())
				.count(),
			1,
			"{} must have exactly one exclusion pattern",
			Entry.Directory
		);

		assert!(
			Excluded.iter().any(|Each| Each == Entry.Directory),
			"{} must be withheld from the product tree",
			Entry.Directory
		);
	}

	let Decision_Of = |Name: &str| {
		Entries
			.iter()
			.find(|Each| Each.Directory == Name)
			.unwrap_or_else(|| panic!("{Name} has no typed built-in decision"))
			.Decision
	};

	assert_eq!(
		Decision_Of("copilot"),
		Exclude::BuiltIn::Decision::Proprietary,
		"copilot stays a proprietary bundled build the product does not ship"
	);

	assert!(
		!Entries
			.iter()
			.any(|Each| Each.Directory == "microsoft-authentication"),
		"microsoft-authentication ships with its pinned Azure MSAL closure and must not carry an omission decision"
	);

	assert!(
		!Exclude::BuiltIn::Patterns
			.contains(&"/extensions/microsoft-authentication"),
		"microsoft-authentication must not be excluded from the product tree"
	);

	assert!(
		matches!(
			Decision_Of("tunnel-forwarding"),
			Exclude::BuiltIn::Decision::Blocked { .. }
		),
		"tunnel-forwarding stays blocked on the missing code-tunnel CLI binary and GitHub authentication session"
	);

	for TestOnly in [
		"vscode-api-tests",
		"vscode-colorize-tests",
		"vscode-colorize-perf-tests",
	] {
		assert_eq!(
			Decision_Of(TestOnly),
			Exclude::BuiltIn::Decision::TestOnly,
			"{TestOnly} is an upstream test-harness-only extension"
		);
	}

	// The shared test-only policy names only pinned upstream test-harness
	// directories and covers every test-only omission. `vscode-test-resolver`
	// is staged and withheld from the product inventory by that policy, not by
	// the BuiltIn family: it stays out of `Entries`/`Patterns` so the `Test`
	// switch can admit it, while the shipping-policy projection records the
	// withheld row from the TestOnlyExtensions policy.
	for Name in TestOnlyExtensions::Const {
		assert!(
			Root.join(Name).is_dir(),
			"TestOnlyExtensions names {Name}, which is not a pinned upstream extension directory"
		);
	}

	assert!(
		TestOnlyExtensions::Const.contains(&"vscode-test-resolver"),
		"the test remote-authority resolver is withheld by the shared test-only policy"
	);

	assert!(
		!Entries.iter().any(|Each| Each.Directory == "vscode-test-resolver")
			&& !Exclude::BuiltIn::Patterns
				.contains(&"/extensions/vscode-test-resolver"),
		"vscode-test-resolver stays staged for the Test switch and must not carry a BuiltIn product-tree omission decision"
	);

	for Entry in Entries
		.iter()
		.filter(|Each| Each.Decision == Exclude::BuiltIn::Decision::TestOnly)
	{
		assert!(
			TestOnlyExtensions::Const.contains(&Entry.Directory),
			"{} must be in TestOnlyExtensions",
			Entry.Directory
		);
	}
}

use Common::Probe::ExtensionScan::Deny::TestOnlyExtensions;
use LibraryRest::{
	Artifact::Server::Candidate::Excluded::Fn as Excluded,
	Exclude,
	Layout,
};
