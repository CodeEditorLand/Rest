//! # Rewrite::Shapes::Payload::Tests::TitlebarIcon_Selects_Theme_Assets

/// The TitlebarIcon payload is enabled for the workbench entries and carries
/// the theme-prefixed selectors and both generated titlebar asset names.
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

	assert!(Program.contains(".window-appicon:not(.codicon)"));

	for Theme in ["vs-dark", "hc-black", "vs", "hc-light"] {
		assert!(
			Program.contains(&format!("\"{Theme}\"")),
			"missing theme selector {Theme}"
		);
	}

	assert!(Program.contains("titlebar-application-icon-dark.svg"));

	assert!(Program.contains("titlebar-application-icon-light.svg"));

	assert!(Program.contains("background-size: 16px"));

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
