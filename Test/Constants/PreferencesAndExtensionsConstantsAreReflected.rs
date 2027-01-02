//! # Test::Constants::PreferencesAndExtensionsConstantsAreReflected: the preferences folder settings path and the workspace extensions config name are reflected

/// The preferences folder settings path and the workspace extensions config
/// name are reflected.
#[test]
pub fn Fn() {
	let Preferences =
		Rows("workbench/services/preferences/common/preferences.ts");

	let Settings = Preferences
		.iter()
		.find(|Each| Each.Name == "FOLDER_SETTINGS_PATH")
		.expect("FOLDER_SETTINGS_PATH is reflected from preferences");

	assert_eq!(Settings.Value, ".vscode/settings.json");

	assert!(
		Settings.Origin.contains("preferences.ts#"),
		"the origin points at preferences.ts: {}",
		Settings.Origin
	);

	let Authority = Preferences
		.iter()
		.find(|Each| Each.Name == "SETTINGS_AUTHORITY")
		.expect("SETTINGS_AUTHORITY is reflected from preferences");

	assert_eq!(Authority.Value, "settings");

	assert!(
		Authority.Origin.contains("preferences.ts#"),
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
		Config.Origin.contains("workspaceExtensionsConfig.ts#"),
		"the origin points at workspaceExtensionsConfig.ts: {}",
		Config.Origin
	);
}

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::Constants;

use crate::Support::Rows::Fn as Rows;
