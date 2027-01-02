//! # Rewrite::Shapes::Payload::Tests::TitlebarIcon_Selects_Theme_Assets: the TitlebarIcon payload is enabled for the workbench entries and links the real compiled titlebar stylesheet instead of assembling CSS at runtime

/// The TitlebarIcon payload is enabled for the workbench entries and links
/// the real compiled titlebar stylesheet instead of assembling CSS at runtime.
#[test]
fn titlebar_icon_payload_selects_theme_assets() {
	let Entry = Payload_Table
		.iter()
		.find(|Entry| Entry.Name == "TitlebarIcon")
		.expect("the TitlebarIcon payload is declared");

	assert!(Enabled(Entry.Name), "TitlebarIcon is enabled by default");

	assert_eq!(Entry.Marker, "__LAND_TITLEBAR_ICON__");

	let Program = &Entry.Program;

	assert!(Program.contains("__LAND_TITLEBAR_ICON__"));

	assert!(Program.contains("_VSCODE_FILE_ROOT"));

	assert!(Program.contains("titlebar-application-icon.css"));

	assert!(Program.contains("\"link\""));

	assert!(Program.contains("\"stylesheet\""));

	assert!(Program.contains("data-land-titlebar-icon"));

	assert!(
		!Program.contains("background-image")
			&& !Program.contains("background-size"),
		"the payload must link the real CSS asset, not assemble CSS strings"
	);

	assert!(
		!Program.contains("-webkit-app-region")
			&& !Program.contains("data-tauri-drag-region"),
		"the titlebar icon payload must not alter the drag region"
	);
}

use crate::Rewrite::Shapes::Payload::Table::Payload_Table::{
	Const as Payload_Table,
	Enabled,
};
