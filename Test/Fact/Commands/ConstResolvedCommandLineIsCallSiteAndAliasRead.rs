//! # Test::Fact::Commands::ConstResolvedCommandLineIsCallSiteAndAliasRead: the pinned VS Code modules: a const-resolved `registerCommand` records the call-site line, and `registerCommandAlias` is read with its own derivation

/// The pinned VS Code modules: a const-resolved `registerCommand` records the
/// call-site line (not the const declaration), and `registerCommandAlias` is
/// read with its own derivation.
#[test]
pub fn Fn() {
	let Editor = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/\
		 browser/parts/editor/editorCommands.ts",
	);

	let Text = std::fs::read_to_string(&Editor).expect("pinned module reads");

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	);

	let Rows = LibraryRest::Fact::Declaration::Commands::From::Fn(
		&Text,
		&Parsed.program,
	);

	let Found: Vec<u32> = Rows
		.iter()
		.filter(|Each| Each.ID == "_workbench.open")
		.filter_map(|Each| Each.Line)
		.collect();

	assert!(
		Found.contains(&473),
		"the fact line is the call site (got {Found:?})"
	);

	assert!(
		!Found.contains(&137),
		"the const declaration is not a row (got {Found:?})"
	);

	let Alias_At = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/editor/\
		 browser/widget/diffEditor/diffEditor.contribution.ts",
	);

	let Alias_Text =
		std::fs::read_to_string(&Alias_At).expect("pinned module reads");

	let Alias_Allocator = oxc_allocator::Allocator::default();

	let Alias_Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Alias_Allocator,
		&Alias_Text,
		oxc_span::SourceType::ts(),
	);

	assert!(
		LibraryRest::Fact::Declaration::Commands::From::Fn(
			&Alias_Text,
			&Alias_Parsed.program
		)
		.iter()
		.any(|Each| {
			Each.ID == "editor.action.diffReview.next"
				&& Each.Derivation == "oxc:registerCommandAlias"
		}),
		"the alias call is read"
	);
}
