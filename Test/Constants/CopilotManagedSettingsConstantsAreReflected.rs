//! # Test::Constants::CopilotManagedSettingsConstantsAreReflected: the managed-settings paths and directory are reflected with exact values

/// The managed-settings paths and directory are reflected with exact values.
#[test]
pub fn Fn() {
	let Rows = Rows("platform/policy/common/copilotManagedSettings.ts");

	for (Name, Value) in [
		(
			"MANAGED_SETTINGS_MACOS_FILE_PATH",
			"/Library/Application Support/GitHubCopilot/managed-settings.json",
		),
		(
			"MANAGED_SETTINGS_LINUX_FILE_PATH",
			"/etc/github-copilot/managed-settings.json",
		),
		("MANAGED_SETTINGS_WINDOWS_DIR", "GitHubCopilot"),
	] {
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

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::Constants;

use crate::Support::Rows::Fn as Rows;
