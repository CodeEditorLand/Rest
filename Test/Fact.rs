//! # Test::Fact: `Fact` macro expanded against the real store
//!
//! ## Contract
//!
//! - `Fact::Services! { "../../Target/Knowledge.redb" }`: expands the
//!   `Services` table and `Known` membership from the redb Service table.
//! - Suite asserts `Services.len() > 700`, `Known("fileService")` and
//!   `Known("telemetryService")` are true, and `Known("notARealService")` is
//!   false.
//! - Refuses an undeclared service id as `Known == false` (mechanism:
//!   `assert!`).
//! - `scan_file_walk_excludes_test_fixtures`: `Rest::Fact::Scan::File::Fn`
//!   selects product `.ts`/`.tsx` and skips `test`/`tests`/`__tests__` segments
//!   and `*.test.ts` names (mechanism: `Is_Test`).
//! - `cosmetic_poison_leaves_commands_unchanged`: appending a comment line or
//!   whitespace to a pinned module does not change the commands
//!   `Fact::Commands::From` extracts (the cosmetic-poison direction of the
//!   environment test).
//! - `helper_parameter_extension_points_resolve_from_call_sites`: the pinned
//!   `chatPromptFilesContribution.ts` helper `registerChatFilesExtensionPoint`
//!   forwards its `point` parameter to `registerExtensionPoint`; `Fact::Match`
//!   resolves the 4 `ChatContributionPoint` ids through the helper's call
//!   sites, and `Fact::Scan::Collect::Fn` on that file yields 4 extension
//!   points.
//! - `menu_array_items_extract_and_same_command_rows_keep_distinct_keys`:
//!   `appendMenuItems` array items extract via `Fact::Menus::From`; two
//!   same-command appends in one module keep distinct `Command@Group@Module@
//!   Line` keys.
//! - `menu_rows_all_extract_distinct_keys_and_preserve_old_rows`: the whole
//!   pinned tree yields 608 menu rows, 608 distinct keys, and preserves every
//!   row of the previous 504-row `Generated/Fact/menus.json`.
//! - `events_nested_type_literal_is_not_attributed_to_enclosing_service`: a
//!   nested object type literal inside a constructor/options parameter does not
//!   leak `onDid*` rows onto the enclosing class (`Fact::Events::From`).
//!
//! ## Limits
//!
//! - Depends on the generated `Target/Knowledge.redb` store.
//! - Asserts membership only, not the service metadata or table order.
//! - The walk test uses a scratch tree of empty modules; it does not parse
//!   them.
//! - The helper-parameter test pins one file and one helper shape (a direct
//!   argument at the parameter's index); other helper shapes are not covered.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

// Services: expanded from the redb Service table.
Fact::Services! { "../../Target/Knowledge.redb" }

/// The macro expands the derived table with the expected membership.
#[test]
fn services_macro_expands_the_derived_table() {
	assert!(
		Services.len() > 700,
		"expected the derived table, got {}",
		Services.len()
	);

	assert!(Known("fileService"), "fileService is a declared VSCode service");

	assert!(
		Known("telemetryService"),
		"telemetryService is a declared VSCode service"
	);

	assert!(!Known("notARealService"), "an undeclared id is not known");
}

/// The candidate-file walk skips test fixtures and keeps product source.
#[test]
fn scan_file_walk_excludes_test_fixtures() {
	let Scratch = std::env::temp_dir()
		.join(format!("rest-fact-scan-file-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Scratch);

	let Files = [
		("vs/platform/instantiation/common/instantiation.ts", "product"),
		(
			"vs/platform/instantiation/test/common/instantiationService.test.ts",
			"test-dir",
		),
		("vs/workbench/api/common/extHost.test.ts", "test-name"),
		("vs/base/common/tests/helper.ts", "tests-dir"),
		("vs/base/common/__tests__/helper.ts", "dunder-tests"),
	];

	for (Relative, _) in Files {
		let At = Scratch.join(Relative);

		std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

		std::fs::write(&At, "export {};\n").expect("write");
	}

	let Found = Rest::Fact::Scan::File::Fn(&Scratch);

	let Names:Vec<&str> =
		Found.iter().map(|(_, Relative)| Relative.as_str()).collect();

	assert!(
		Names.contains(&"vs/platform/instantiation/common/instantiation.ts"),
		"product source is selected: {Names:?}"
	);

	for (Relative, Kind) in Files {
		if Kind == "product" {
			continue;
		}

		assert!(
			!Names.contains(&Relative),
			"{Kind} path must be skipped: {Relative}"
		);
	}

	let _ = std::fs::remove_dir_all(&Scratch);
}

/// The pinned VS Code modules: a const-resolved `registerCommand` records the
/// call-site line (not the const declaration), and `registerCommandAlias` is
/// read with its own derivation.
#[test]
fn const_resolved_command_line_is_call_site_and_alias_read() {
	let Editor = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/\
		 browser/parts/editor/editorCommands.ts",
	);

	let Text = std::fs::read_to_string(&Editor).expect("pinned module reads");

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = oxc_parser::Parser::new(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	)
	.parse();

	let Rows = Rest::Fact::Commands::From(&Text, &Parsed.program);

	let Found:Vec<u32> = Rows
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

	let Alias_Parsed = oxc_parser::Parser::new(
		&Alias_Allocator,
		&Alias_Text,
		oxc_span::SourceType::ts(),
	)
	.parse();

	let Alias_Rows =
		Rest::Fact::Commands::From(&Alias_Text, &Alias_Parsed.program);

	assert!(
		Alias_Rows.iter().any(|Each| {
			Each.ID == "editor.action.diffReview.next"
				&& Each.Derivation == "oxc:registerCommandAlias"
		}),
		"the alias call is read"
	);
}

/// The cross-file constant table resolves an imported channel-name constant.
#[test]
fn consts_scan_resolves_imported_channel_name() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src",
	);

	let Decl = Root.join("vs/platform/files/common/diskFileSystemProviderClient.ts");

	let Use = Root.join("vs/code/electron-main/app.ts");

	let Decl_Text =
		std::fs::read_to_string(&Decl).expect("the declaration module reads");

	let Use_Text =
		std::fs::read_to_string(&Use).expect("the use module reads");

	let Table = Rest::Fact::Consts::Scan(&[(&Decl, &Decl_Text), (&Use, &Use_Text)]);

	assert_eq!(
		Table
			.get("LOCAL_FILE_SYSTEM_CHANNEL_NAME")
			.map(|Each| Each.as_str()),
		Some("localFilesystem"),
		"the imported channel-name constant resolves"
	);
}

/// Cosmetic poison (an appended comment) leaves the extracted commands equal.
#[test]
fn cosmetic_poison_leaves_commands_unchanged() {
	let At = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/\
		 browser/actions/windowActions.ts",
	);

	let Text = std::fs::read_to_string(&At).expect("pinned module reads");

	let Extract = |Source:&str| -> Vec<(String, Option<u32>)> {
		let Allocator = oxc_allocator::Allocator::default();

		let Parsed = oxc_parser::Parser::new(
			&Allocator,
			Source,
			oxc_span::SourceType::ts(),
		)
		.parse();

		let mut Rows:Vec<(String, Option<u32>)> =
			Rest::Fact::Commands::From(Source, &Parsed.program)
				.into_iter()
				.map(|Each| (Each.ID, Each.Line))
				.collect();

		Rows.sort();

		Rows
	};

	let Baseline = Extract(&Text);

	assert!(!Baseline.is_empty(), "the pinned module registers commands");

	let Poisons = [
		("comment", format!("{Text}\n// cosmetic poison: comment only\n")),
		("whitespace", format!("{Text}\n   \n	\n")),
	];

	for (Kind, Poisoned) in &Poisons {
		assert_eq!(
			Baseline,
			Extract(Poisoned),
			"{Kind} cosmetic poison must not change the extracted commands"
		);
	}
}

/// A key that is a parameter of a same-file helper function resolves through
/// the helper's call sites: the 4 `ChatContributionPoint` extension points.
#[test]
fn helper_parameter_extension_points_resolve_from_call_sites() {
	let Relative =
		"vs/workbench/contrib/chat/common/promptSyntax/chatPromptFilesContribution.ts";

	let At = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src",
	)
	.join(Relative);

	let Text = std::fs::read_to_string(&At).expect("pinned module reads");

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = oxc_parser::Parser::new(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	)
	.parse();

	assert!(
		Parsed.diagnostics.is_empty(),
		"the pinned module parses: {:?}",
		Parsed.diagnostics
	);

	let Table = Rest::Fact::Enums::Scan(&[(&At, &Text)]);

	let Kinds = Rest::Fact::Kinds::Defaults();

	let Keys:Vec<String> = Rest::Fact::Match::From_With(
		&Text,
		&Parsed.program,
		&Kinds,
		&Table,
	)
	.into_iter()
	.filter(|Each| Each.ID == "ExtensionPoints")
	.map(|Each| Each.Key)
	.collect();

	for Wanted in [
		"chatPromptFiles",
		"chatInstructions",
		"chatAgents",
		"chatSkills",
	] {
		assert!(
			Keys.iter().any(|Each| Each == Wanted),
			"expected {Wanted} in {Keys:?}"
		);
	}

	let Partial = Rest::Fact::Scan::Collect::Fn(
		&At,
		Relative,
		Some(&Text),
		&Kinds,
		&Table,
	);

	let Ids:Vec<&str> = Partial
		.ExtensionPoints
		.iter()
		.map(|Each| Each.ID.as_str())
		.collect();

	assert_eq!(
		Partial.ExtensionPoints.len(),
		4,
		"the helper's four call sites yield four extension points: {Ids:?}"
	);

	for Wanted in [
		"chatPromptFiles",
		"chatInstructions",
		"chatAgents",
		"chatSkills",
	] {
		assert!(
			Ids.contains(&Wanted),
			"expected {Wanted} in {Ids:?}"
		);
	}
}

/// Menu items: the `appendMenuItems` array form yields one row per item, and
/// two same-command appends in one module keep distinct keys (line included).
#[test]
fn menu_array_items_extract_and_same_command_rows_keep_distinct_keys() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src",
	);

	let Array_Relative =
		"vs/workbench/browser/parts/auxiliarybar/auxiliaryBarActions.ts";

	let Array_At = Root.join(Array_Relative);

	let Array_Text =
		std::fs::read_to_string(&Array_At).expect("pinned module reads");

	let Array_Allocator = oxc_allocator::Allocator::default();

	let Array_Parsed = oxc_parser::Parser::new(
		&Array_Allocator,
		&Array_Text,
		oxc_span::SourceType::ts(),
	)
	.parse();

	let Array_Consts = {
		let mut Table = bbtree::unsync::BBTreeMap::new();

		for (Key, Value) in Rest::Fact::Enums::From(&Array_Parsed.program) {
			Table.insert(Key, Value);
		}

		Table
	};

	let Array_Rows =
		Rest::Fact::Menus::From(&Array_Text, &Array_Parsed.program, &Array_Consts);

	let At_Call:Vec<&Store::Menu::Type> = Array_Rows
		.iter()
		.filter(|Each| Each.Line == Some(132))
		.collect();

	assert!(
		At_Call.len() >= 3,
		"the appendMenuItems array yields one row per item (got {})",
		At_Call.len()
	);

	assert!(
		Array_Rows.iter().any(|Each| Each.Line == Some(77)),
		"the appendMenuItem call yields its own row: {:?}",
		Array_Rows.iter().map(|Each| Each.Line).collect::<Vec<_>>()
	);

	assert!(
		At_Call.iter().all(|Each| !Each.Command.is_empty()),
		"every extracted item names a command"
	);

	let Collapse_Relative =
		"vs/sessions/contrib/chat/browser/chat.contribution.ts";

	let Collapse_At = Root.join(Collapse_Relative);

	let Collapse_Text =
		std::fs::read_to_string(&Collapse_At).expect("pinned module reads");

	let Collapse_Allocator = oxc_allocator::Allocator::default();

	let Collapse_Parsed = oxc_parser::Parser::new(
		&Collapse_Allocator,
		&Collapse_Text,
		oxc_span::SourceType::ts(),
	)
	.parse();

	let Collapse_Consts = {
		let mut Table = bbtree::unsync::BBTreeMap::new();

		for (Key, Value) in Rest::Fact::Enums::From(&Collapse_Parsed.program)
		{
			Table.insert(Key, Value);
		}

		Table
	};

	let mut Collapse_Rows = Rest::Fact::Menus::From(
		&Collapse_Text,
		&Collapse_Parsed.program,
		&Collapse_Consts,
	);

	for Each in &mut Collapse_Rows {
		Each.Module = Collapse_Relative.to_string();
	}

	let Same:Vec<&Store::Menu::Type> = Collapse_Rows
		.iter()
		.filter(|Each| {
			Each.Command == "toggleSessionActivityBarCommand"
				&& Each.Group == "zz_view"
		})
		.collect();

	assert_eq!(
		Same.len(),
		2,
		"two same-command appends in one module yield two rows: {Same:?}"
	);

	let Lines:Vec<Option<u32>> = Same.iter().map(|Each| Each.Line).collect();

	assert!(
		Lines.contains(&Some(326)) && Lines.contains(&Some(333)),
		"the two append sites keep their own lines: {Lines:?}"
	);

	assert_ne!(
		Same[0].Key(),
		Same[1].Key(),
		"the Store key includes the line so the pair stays distinct"
	);
}

/// The whole pinned tree yields the oracle's 608 menu items, every key distinct
/// (`Command@Group@Module@Line`), and every one of the previous 504 rows
/// preserved.
#[test]
fn menu_rows_all_extract_distinct_keys_and_preserve_old_rows() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src",
	);

	let Mut_Paths = Rest::Fact::Scan::File::Fn(&Root);

	let Table = bbtree::unsync::BBTreeMap::new();

	let mut Rows:Vec<Store::Menu::Type> = Vec::new();

	for (Path, Relative) in Mut_Paths {
		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		if !Text.contains("appendMenuItem") {
			continue;
		}

		let Allocator = oxc_allocator::Allocator::default();

		let Parsed = oxc_parser::Parser::new(
			&Allocator,
			&Text,
			oxc_span::SourceType::ts(),
		)
		.parse();

		if !Parsed.diagnostics.is_empty() {
			continue;
		}

		for mut One in
			Rest::Fact::Menus::From(&Text, &Parsed.program, &Table)
		{
			One.Module = Relative.clone();

			Rows.push(One);
		}
	}

	let Keys:std::collections::HashSet<String> =
		Rows.iter().map(|Each| Each.Key()).collect();

	let Old_Text = std::fs::read_to_string(
		std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("Generated/Fact/menus.json"),
	)
	.expect("old menus json reads");

	let Old:Vec<serde_json::Value> =
		serde_json::from_str(&Old_Text).expect("old menus json parses");

	let New_Tuples:std::collections::HashSet<(String, String, String, String, Option<u32>)> =
		Rows.iter()
			.map(|Each| {
				(
					Each.Command.clone(),
					Each.Group.clone(),
					Each.When.clone(),
					Each.Module.clone(),
					Each.Line,
				)
			})
			.collect();

	let mut Missing = 0usize;

	for One in &Old {
		let Tuple = (
			One["Command"].as_str().unwrap_or("").to_string(),
			One["Group"].as_str().unwrap_or("").to_string(),
			One["When"].as_str().unwrap_or("").to_string(),
			One["Module"].as_str().unwrap_or("").to_string(),
			One["Line"].as_u64().map(|Each| Each as u32),
		);

		if !New_Tuples.contains(&Tuple) {
			Missing += 1;
			if Missing <= 5 {
				eprintln!("MISSING {Tuple:?}");
			}
		}
	}

	eprintln!(
		"rows={} distinct_keys={} old={} missing={}",
		Rows.len(),
		Keys.len(),
		Old.len(),
		Missing
	);

	assert_eq!(Rows.len(), 608);
	assert_eq!(Keys.len(), 608);
	assert_eq!(Missing, 0);
}

/// The events collector reads only direct interface/class members: a nested
/// object type literal in a constructor/options parameter is not attributed to
/// the enclosing class (Prime-assist events oracle, the 30 facts-only rows).
#[test]
fn events_nested_type_literal_is_not_attributed_to_enclosing_service() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src",
	);

	let Path = Root
		.join("vs/platform/extensionManagement/common/extensionTipsService.ts");

	let Text = std::fs::read_to_string(&Path)
		.expect("extensionTipsService.ts reads");

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = oxc_parser::Parser::new(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	)
	.parse();

	assert!(Parsed.diagnostics.is_empty(), "the pinned module parses");

	let Events = Rest::Fact::Events::From(&Text, &Parsed.program);

	assert!(
		!Events.iter().any(|Each| {
			Each.Service == "AbstractNativeExtensionTipsService"
				&& (Each.Name == "onDidOpenMainWindow"
					|| Each.Name == "onDidFocusMainWindow")
		}),
		"a nested type literal is not attributed to the enclosing class"
	);
}
