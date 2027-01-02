//! # Test::Constants: the upstream managed-settings and workspace constants
//!
//! ## Contract
//!
//! - `Fact::Upstream::Constants::Fn(<Text>, <Program>, <Relative>)` over any
//!   upstream file returns its exported string constants with exact values and
//!   an `Origin` (`<file>#<Name>`) naming the declaring file and exported
//!   symbol; no hand pointer list gates which files contribute.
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

#[path = "Constants/Support.rs"]
pub mod Support;
#[path = "Constants/CopilotManagedSettingsConstantsAreReflected.rs"]
pub mod CopilotManagedSettingsConstantsAreReflected;
#[path = "Constants/FolderConfigurationConstantsAreReflected.rs"]
pub mod FolderConfigurationConstantsAreReflected;
#[path = "Constants/PreferencesAndExtensionsConstantsAreReflected.rs"]
pub mod PreferencesAndExtensionsConstantsAreReflected;
#[path = "Constants/ExtensionStorageConstantsAreReflected.rs"]
pub mod ExtensionStorageConstantsAreReflected;

#[path = "Constants/ExportedConstantsAreDerivedWithoutPointers.rs"]
pub mod ExportedConstantsAreDerivedWithoutPointers;
