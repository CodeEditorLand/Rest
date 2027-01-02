//! # Test::Constants::FolderConfigurationConstantsAreReflected: the folder configuration constants are reflected, including the template built from the two folder names

/// The folder configuration constants are reflected, including the template
/// built from the two folder names.
#[test]
pub fn Fn() {
	let Rows = Rows("workbench/services/configuration/common/configuration.ts");

	for (Name, Value) in [
		("FOLDER_CONFIG_FOLDER_NAME", ".vscode"),
		("FOLDER_SETTINGS_NAME", "settings"),
		("FOLDER_SETTINGS_PATH", ".vscode/settings.json"),
		("TASKS_CONFIGURATION_KEY", "tasks"),
		("LAUNCH_CONFIGURATION_KEY", "launch"),
	] {
		let One = Rows
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("{Name} is reflected"));

		assert_eq!(One.Value, Value, "{Name} resolves to the exact value");

		assert!(
			One.Origin.contains("configuration.ts#"),
			"{Name} carries its origin: {}",
			One.Origin
		);
	}
}

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::Constants;

use crate::Support::Rows::Fn as Rows;
