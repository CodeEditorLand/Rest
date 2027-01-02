//! # Test::Fact::Match::HelperParameterExtensionPointsResolveFromCallSites: a key that is a parameter of a same-file helper function resolves through the helper's call sites: the 4 `ChatContributionPoint` extension points

/// A key that is a parameter of a same-file helper function resolves through
/// the helper's call sites: the 4 `ChatContributionPoint` extension points.
#[test]
pub fn Fn() {
	let Relative = "vs/workbench/contrib/chat/common/promptSyntax/chatPromptFilesContribution.ts";

	let At = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src")
		.join(Relative);

	let Text = std::fs::read_to_string(&At).expect("pinned module reads");

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	);

	assert!(
		Parsed.diagnostics.is_empty(),
		"the pinned module parses: {:?}",
		Parsed.diagnostics
	);

	let Table = LibraryRest::Fact::Member::Enums::Scan::Fn(&[(&At, &Text)]);

	let Kinds = LibraryRest::Fact::Analysis::Kinds::Defaults::Fn();

	let Keys: Vec<String> =
		LibraryRest::Fact::Analysis::Match::Entry::From_With::Fn(
			&Text,
			&Parsed.program,
			&Kinds,
			&Table,
		)
		.into_iter()
		.filter(|Each| Each.ID == "ExtensionPoints")
		.map(|Each| Each.Key)
		.collect();

	for Wanted in
		["chatPromptFiles", "chatInstructions", "chatAgents", "chatSkills"]
	{
		assert!(
			Keys.iter().any(|Each| Each == Wanted),
			"expected {Wanted} in {Keys:?}"
		);
	}

	let Partial = LibraryRest::Fact::Scan::Collect::Fn(
		&At,
		Relative,
		Some(&Text),
		&Kinds,
		&Table,
	);

	let IDs: Vec<&str> =
		Partial.ExtensionPoints.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(
		Partial.ExtensionPoints.len(),
		4,
		"the helper's four call sites yield four extension points: {IDs:?}"
	);

	for Wanted in
		["chatPromptFiles", "chatInstructions", "chatAgents", "chatSkills"]
	{
		assert!(IDs.contains(&Wanted), "expected {Wanted} in {IDs:?}");
	}
}
