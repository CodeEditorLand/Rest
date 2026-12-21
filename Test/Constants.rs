//! # Test::Constants: the upstream managed-settings and workspace constants
//!
//! ## Contract
//!
//! - `Fact::Constants::From(<Text>, <Program>, <Relative>)` over the pinned
//!   upstream files returns the requested symbols with exact values and an
//!   `Origin` (`<file>:<line>`) ending in the declaring file name.
//! - `MUST` resolve `export const` declarations, constant identifiers and
//!   template literals with identifier substitutions (`configuration.ts`'s
//!   `FOLDER_SETTINGS_PATH`).
//!
//! ## Limits
//!
//! - Reads the pinned upstream files only; asserts the pointed rows, not the
//!   full table.
//!
//! Because: the managed-settings and workspace paths are upstream knowledge;
//! this test pins the reflection against the real files.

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

use std::path::PathBuf;

use Rest::Fact::Constants;

/// Reflect one pinned upstream file and return its rows.
fn Rows(Relative:&str) -> Vec<Constants::Row> {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src/vs")
		.join(Relative);

	let Text = std::fs::read_to_string(&Path).unwrap_or_else(|_| {
		panic!("the upstream file is readable: {Relative}")
	});

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed =
		oxc_parser::Parser::new(&Allocator, &Text, oxc_span::SourceType::ts())
			.parse();

	assert!(
		Parsed.diagnostics.is_empty(),
		"the upstream file parses: {Relative}"
	);

	let Rows =
		Constants::From(&Text, &Parsed.program, &format!("vs/{Relative}"));

	assert!(!Rows.is_empty(), "the file's constants are reflected: {Relative}");

	for Each in &Rows {
		assert!(!Each.Origin.is_empty(), "every row carries its origin");

		assert!(
			Each.Origin.contains(&format!("{Relative}:")),
			"the origin points at the declaring file: {}",
			Each.Origin
		);
	}

	Rows
}

/// The managed-settings paths and directory are reflected with exact values.
#[test]
fn CopilotManagedSettingsConstantsAreReflected() {
	let Rows = Rows("platform/policy/common/copilotManagedSettings.ts");

	let Expected = [
		(
			"MANAGED_SETTINGS_MACOS_FILE_PATH",
			"/Library/Application Support/GitHubCopilot/managed-settings.json",
		),
		(
			"MANAGED_SETTINGS_LINUX_FILE_PATH",
			"/etc/github-copilot/managed-settings.json",
		),
		("MANAGED_SETTINGS_WINDOWS_DIR", "GitHubCopilot"),
	];

	for (Name, Value) in Expected {
		let One = Rows
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("{Name} is reflected"));

		assert_eq!(One.Value, Value, "{Name} resolves to the exact value");

		assert!(
			One.Origin.contains("copilotManagedSettings.ts:"),
			"{Name} carries its origin: {}",
			One.Origin
		);
	}
}

/// The folder configuration constants are reflected, including the template
/// built from the two folder names.
#[test]
fn FolderConfigurationConstantsAreReflected() {
	let Rows = Rows("workbench/services/configuration/common/configuration.ts");

	let Expected = [
		("FOLDER_CONFIG_FOLDER_NAME", ".vscode"),
		("FOLDER_SETTINGS_NAME", "settings"),
		("FOLDER_SETTINGS_PATH", ".vscode/settings.json"),
		("TASKS_CONFIGURATION_KEY", "tasks"),
		("LAUNCH_CONFIGURATION_KEY", "launch"),
	];

	for (Name, Value) in Expected {
		let One = Rows
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("{Name} is reflected"));

		assert_eq!(One.Value, Value, "{Name} resolves to the exact value");

		assert!(
			One.Origin.contains("configuration.ts:"),
			"{Name} carries its origin: {}",
			One.Origin
		);
	}
}

/// The preferences folder settings path and the workspace extensions config
/// name are reflected.
#[test]
fn PreferencesAndExtensionsConstantsAreReflected() {
	let Preferences =
		Rows("workbench/services/preferences/common/preferences.ts");

	let Settings = Preferences
		.iter()
		.find(|Each| Each.Name == "FOLDER_SETTINGS_PATH")
		.expect("FOLDER_SETTINGS_PATH is reflected from preferences");

	assert_eq!(Settings.Value, ".vscode/settings.json");

	assert!(
		Settings.Origin.contains("preferences.ts:"),
		"the origin points at preferences.ts: {}",
		Settings.Origin
	);

	let Authority = Preferences
		.iter()
		.find(|Each| Each.Name == "SETTINGS_AUTHORITY")
		.expect("SETTINGS_AUTHORITY is reflected from preferences");

	assert_eq!(Authority.Value, "settings");

	assert!(
		Authority.Origin.contains("preferences.ts:"),
		"the origin points at preferences.ts: {}",
		Authority.Origin
	);

	let Extensions = Rows(
		"workbench/services/extensionRecommendations/common/workspaceExtensionsConfig.ts",
	);

	let Config = Extensions
		.iter()
		.find(|Each| Each.Name == "EXTENSIONS_CONFIG")
		.expect("EXTENSIONS_CONFIG is reflected");

	assert_eq!(Config.Value, ".vscode/extensions.json");

	assert!(
		Config.Origin.contains("workspaceExtensionsConfig.ts:"),
		"the origin points at workspaceExtensionsConfig.ts: {}",
		Config.Origin
	);
}

/// The extension storage path constants are reflected.
#[test]
fn ExtensionStorageConstantsAreReflected() {
	let Rows =
		Rows("platform/extensionManagement/common/extensionManagement.ts");

	let Expected = [
		("DISABLED_EXTENSIONS_STORAGE_PATH", "extensionsIdentifiers/disabled"),
		("ENABLED_EXTENSIONS_STORAGE_PATH", "extensionsIdentifiers/enabled"),
	];

	for (Name, Value) in Expected {
		let One = Rows
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("{Name} is reflected"));

		assert_eq!(One.Value, Value, "{Name} resolves to the exact value");

		assert!(
			One.Origin.contains("extensionManagement.ts:"),
			"{Name} carries its origin: {}",
			One.Origin
		);
	}
}
