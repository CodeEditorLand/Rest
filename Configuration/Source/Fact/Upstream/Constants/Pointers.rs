//! # Fact::Upstream::Constants::Pointers: the upstream files Land mirrors constants from
//!
//! ## Contract
//!
//! - `Const`: the hand-authored pointer list of `(Relative file suffix,
//!   symbols)` pairs; each entry names one upstream file (matched by suffix
//!   against the scan's root-relative path) and the exported constants Land
//!   reads from it.
//! - `MUST` name a real upstream file and only constants it exports (mechanism:
//!   `Fn` resolves each symbol and skips a missing one).
//!
//! ## Limits
//!
//! - Does not derive the list from the upstream source; it is maintained by
//!   hand when the build needs a new upstream constant.
//! - A suffix must be unique enough: the first matching entry wins.

/// The hand-authored pointer list: each entry is the suffix of one upstream
/// file and the exported constant names read from it.
pub const Const:&[(&str, &[&str])] = &[
	(
		"platform/policy/common/copilotManagedSettings.ts",

		&[
			"MANAGED_SETTINGS_MACOS_FILE_PATH",

			"MANAGED_SETTINGS_LINUX_FILE_PATH",

			"MANAGED_SETTINGS_WINDOWS_DIR",
		],
	),

	(
		"workbench/services/configuration/common/configuration.ts",

		&[
			"FOLDER_CONFIG_FOLDER_NAME",

			"FOLDER_SETTINGS_NAME",

			"FOLDER_SETTINGS_PATH",

			"TASKS_CONFIGURATION_KEY",

			"LAUNCH_CONFIGURATION_KEY",
		],
	),

	(
		"workbench/services/preferences/common/preferences.ts",

		&["FOLDER_SETTINGS_PATH", "SETTINGS_AUTHORITY"],
	),

	(
		"platform/extensionManagement/common/extensionManagement.ts",

		&[
			"DISABLED_EXTENSIONS_STORAGE_PATH",

			"ENABLED_EXTENSIONS_STORAGE_PATH",
		],
	),

	(
		"workbench/services/extensionRecommendations/common/workspaceExtensionsConfig.ts",

		&["EXTENSIONS_CONFIG"],
	),
];
