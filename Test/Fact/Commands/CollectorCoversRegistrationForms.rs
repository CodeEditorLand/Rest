//! # Test::Fact::Commands::CollectorCoversRegistrationForms: the collector covers every command registration shape and the IDs the 189-row generated table lost

/// The collector covers every command registration shape and the IDs the
/// 189-row generated table lost.
#[test]
pub fn Fn() {
	let Found = IDs(r#"
CommandsRegistry.registerCommand('synthetic.register', () => {});
CommandsRegistry.registerCommand({ id: 'synthetic.object', handler: () => {} });
new ApiCommand('synthetic.api', 'synthetic.api.internal', 'desc', []);
registerAction2(class extends Action2 {
	constructor() {
		super({ id: 'synthetic.action2', title: 'x' });
	}
});
class SyntheticEditorAction extends EditorAction {
	constructor() {
		super({ id: 'synthetic.editorAction', title: 'x' });
	}
}
class SyntheticStaticAction extends Action2 {
	static readonly ID = 'synthetic.static';
	constructor() {
		super({ id: SyntheticStaticAction.ID, title: 'x' });
	}
}
toAction({ id: 'synthetic.toAction', label: 'x', run: () => {} });
KeybindingsRegistry.registerCommandAndKeybindingRule({
	id: 'synthetic.keybindingRule',
	handler: () => {}
});
KeybindingsRegistry.registerKeybindingRule({
	id: 'synthetic.keybindingOnly',
	handler: () => {}
});
KeybindingsRegistry.registerKeybindingRule({
	id: '',
	primary: KeyCode.Escape,
});
const syntheticCommand: IAction2Options = {
	id: 'synthetic.actionOptions',
	title: 'x'
};
"#);

	for Expected in [
		"synthetic.register",
		"synthetic.object",
		"synthetic.api",
		"synthetic.api.internal",
		"synthetic.action2",
		"synthetic.editorAction",
		"synthetic.static",
		"synthetic.toAction",
		"synthetic.keybindingRule",
		"synthetic.keybindingOnly",
		"synthetic.actionOptions",
	] {
		assert!(
			Found.contains(&Expected.to_string()),
			"missing {Expected}; got {Found:?}"
		);
	}

	assert!(
		!Found.iter().any(|Each| Each.is_empty()),
		"an empty id is a keybinding-only rule, not a command; got {Found:?}"
	);

	let Enums = LibraryRest::Fact::Member::Consts::Scan::Fn(&[(
		std::path::Path::new("const.ts"),
		"export const SYNTHETIC_CROSS_FILE_COMMAND_ID = 'synthetic.crossFile';",
	)]);

	let Found = IDs_With(
		"CommandsRegistry.registerCommand({ \
		id: SYNTHETIC_CROSS_FILE_COMMAND_ID, handler: () => {} });",
		&Enums,
	);

	assert!(
		Found.contains(&"synthetic.crossFile".to_string()),
		"cross-file constant must resolve; got {Found:?}"
	);

	let Cases: &[(&str, &[&str])] = &[
		(
			"vs/workbench/api/common/extHostApiCommands.ts",
			&[
				"vscode.open",
				"_workbench.open",
				"setContext",
				"_setContext",
				"_workbench.editSessions.actions.continueEditSession",
				"vscode.experimental.editSession.continue",
			],
		),
		(
			"vs/editor/contrib/format/browser/formatActions.ts",
			&["editor.action.formatDocument"],
		),
		(
			"vs/sessions/contrib/canvases/electron-browser/pinnedCanvasActions.ts",
			&["workbench.action.agentSessions.addCanvasToSidebar"],
		),
		(
			"vs/workbench/browser/actions/workspaceActions.ts",
			&["workbench.action.files.openFile"],
		),
		(
			"vs/workbench/browser/actions/windowActions.ts",
			&["workbench.action.reloadWindow"],
		),
		(
			"vs/workbench/contrib/preferences/browser/preferences.contribution.ts",
			&[
				"_workbench.action.openFolderSettings",
				"_workbench.openUserSettingsEditor",
			],
		),
		(
			"vs/workbench/contrib/editSessions/browser/editSessions.contribution.ts",
			&[
				"_workbench.editSessions.actions.continueEditSession",
				"_workbench.editSessions.actions.continueEditSession.openLocalFolder",
			],
		),
		(
			"vs/workbench/contrib/extensions/electron-browser/extensionsActions.ts",
			&["_workbench.extensions.action.cleanUpExtensionsFolder"],
		),
		(
			"vs/workbench/contrib/multiDiffEditor/browser/scmMultiDiffSourceResolver.ts",
			&["_workbench.openScmMultiDiffEditor"],
		),
		(
			"vs/workbench/browser/actions/workspaceCommands.ts",
			&["vscode.openFolder"],
		),
	];

	for (File, Expected) in Cases {
		let Found = Pinned(File);

		for ID in *Expected {
			assert!(
				Found.contains(&ID.to_string()),
				"{File} should yield {ID}; got {Found:?}"
			);
		}
	}

	let Constants_At =
		Pinned_Path("vs/workbench/contrib/files/browser/fileConstants.ts");

	let Constants =
		std::fs::read_to_string(&Constants_At).expect("constants read");

	let Enums = LibraryRest::Fact::Member::Consts::Scan::Fn(&[(
		Constants_At.as_path(),
		Constants.as_str(),
	)]);

	let Found = Pinned_With(
		"vs/workbench/contrib/files/browser/fileCommands.ts",
		&Enums,
	);

	assert!(
		Found.contains(&"workbench.action.files.save".to_string()),
		"cross-file const keybinding rule must resolve; got {Found:?}"
	);
}

fn IDs(Source: &str) -> Vec<String> {
	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		oxc_span::SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	LibraryRest::Fact::Declaration::Commands::From::Fn(Source, &Parsed.program)
		.into_iter()
		.map(|Each| Each.ID)
		.collect()
}

fn IDs_With(
	Source: &str,

	Enums: &bbtree::unsync::BBTreeMap<String, String>,
) -> Vec<String> {
	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		oxc_span::SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	LibraryRest::Fact::Declaration::Commands::From::With(
		Source,
		&Parsed.program,
		Enums,
	)
	.into_iter()
	.map(|Each| Each.ID)
	.collect()
}

fn Pinned(Relative: &str) -> Vec<String> {
	let Path = Pinned_Path(Relative);

	let Text = std::fs::read_to_string(&Path).expect("pinned module reads");

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	);

	assert!(
		Parsed.diagnostics.is_empty(),
		"pinned module must parse: {Relative}"
	);

	LibraryRest::Fact::Declaration::Commands::From::Fn(&Text, &Parsed.program)
		.into_iter()
		.map(|Each| Each.ID)
		.collect()
}

fn Pinned_With(
	Relative: &str,

	Enums: &bbtree::unsync::BBTreeMap<String, String>,
) -> Vec<String> {
	let Path = Pinned_Path(Relative);

	let Text = std::fs::read_to_string(&Path).expect("pinned module reads");

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	);

	assert!(
		Parsed.diagnostics.is_empty(),
		"pinned module must parse: {Relative}"
	);

	LibraryRest::Fact::Declaration::Commands::From::With(
		&Text,
		&Parsed.program,
		Enums,
	)
	.into_iter()
	.map(|Each| Each.ID)
	.collect()
}

fn Pinned_Path(Relative: &str) -> std::path::PathBuf {
	std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src")
		.join(Relative)
}
