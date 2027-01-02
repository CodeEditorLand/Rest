//! # Test::Fact::Commands::CollectorCoversReferencedCommandSet: the collector over the pinned tree produces every ID Mountain references through `Command::Registry::ID::*`; the 3906-row baseline also

/// The collector over the pinned tree produces every ID Mountain references
/// through `Command::Registry::ID::*`; the 3906-row baseline also contains
/// broader non-command ids (settings, view containers, extension ids), so it
/// is not used as the collector oracle here.
#[test]
pub fn Fn() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src");

	let Paths = LibraryRest::Fact::Scan::File::Fn::Fn(&Root);

	let mut Sources: Vec<(std::path::PathBuf, String, String)> = Vec::new();

	for (Path, Relative) in Paths {
		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		Sources.push((Path, Relative, Text));
	}

	let Texts: Vec<(&std::path::Path, &str)> = Sources
		.iter()
		.map(|(Path, _, Text)| (Path.as_path(), Text.as_str()))
		.collect();

	let mut Enums = LibraryRest::Fact::Member::Enums::Scan::Fn(&Texts);

	for (Key, Value) in LibraryRest::Fact::Member::Consts::Scan::Fn(&Texts) {
		Enums.insert(Key, Value);
	}

	let Markers = [
		"registerCommand",
		"ApiCommand",
		"registerAction2",
		"toAction",
		"registerCommandAndKeybindingRule",
		"registerKeybindingRule",
		"super(",
		"static readonly ID",
		"IAction2Options",
	];

	let mut Found: BBTreeSet<String> = BBTreeSet::new();

	for (_, Relative, Text) in &Sources {
		if !Markers.iter().any(|Marker| Text.contains(*Marker)) {
			continue;
		}

		let Allocator = oxc_allocator::Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
			&Allocator,
			Text,
			oxc_span::SourceType::ts(),
		);

		if !Parsed.diagnostics.is_empty() {
			eprintln!("skipped unparsed {Relative}");

			continue;
		}

		for Row in LibraryRest::Fact::Declaration::Commands::From::With(
			Text,
			&Parsed.program,
			&Enums,
		) {
			Found.insert(Row.ID);
		}
	}

	let Referenced = [
		"_workbench.action.openFolderSettings",
		"_workbench.editSessions.actions.continueEditSession",
		"_workbench.editSessions.actions.continueEditSession.openLocalFolder",
		"_workbench.extensions.action.cleanUpExtensionsFolder",
		"_workbench.openScmMultiDiffEditor",
		"_workbench.openUserSettingsEditor",
		"editor.action.formatDocument",
		"setContext",
		"vscode.open",
		"vscode.openFolder",
		"workbench.action.files.openFile",
		"workbench.action.files.save",
		"workbench.action.reloadWindow",
	];

	let Missing: Vec<&str> = Referenced
		.iter()
		.copied()
		.filter(|Each| !Found.contains(*Each))
		.collect();

	eprintln!("collected={} referenced_missing={}", Found.len(), Missing.len());

	assert!(
		Missing.is_empty(),
		"collector missed Mountain-referenced command ids: {Missing:?}"
	);
}

use bbtree::unsync::BBTreeSet;
