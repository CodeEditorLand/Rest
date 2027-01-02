//! # Rewrite::Pass::Icon::Tests::titlebar_icons_overlay_with_theme_variants: the pass overlays both theme-aware titlebar icons next to the generic product logo, and a repeat run reports them unchanged

/// The pass overlays both theme-aware titlebar icons next to the generic
/// product logo, and a repeat run reports them unchanged.
#[test]
fn titlebar_icons_overlay_with_theme_variants() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path().join("Microsoft/VSCode/out");

	let Media = Root.join("vs/workbench/browser/media");

	let Prepared = Directory.path().join("Icon");

	std::fs::create_dir_all(&Media).unwrap();

	std::fs::create_dir_all(&Prepared).unwrap();

	for Name in [
		"titlebar-application-icon-dark.svg",
		"titlebar-application-icon-light.svg",
	] {
		std::fs::write(Media.join(Name), "<svg id=\"upstream-titlebar\"/>")
			.unwrap();

		std::fs::write(Prepared.join(Name), format!("<svg id=\"{Name}\"/>"))
			.unwrap();
	}

	let First = Files(&Root, false);

	assert_eq!(
		First.Written.len(),
		3,
		"both titlebar icons and the titlebar stylesheet are written"
	);

	assert_eq!(First.Unchanged, 0);

	for Name in [
		"titlebar-application-icon-dark.svg",
		"titlebar-application-icon-light.svg",
	] {
		assert_eq!(
			std::fs::read_to_string(Media.join(Name)).unwrap(),
			format!("<svg id=\"{Name}\"/>"),
			"{Name} carries the prepared bytes"
		);
	}

	let Stylesheet =
		std::fs::read_to_string(Media.join("titlebar-application-icon.css"))
			.unwrap();

	for Theme in ["vs-dark", "hc-black", "vs", "hc-light"] {
		assert!(
			Stylesheet
				.contains(&format!(".monaco-workbench.{Theme} .part.titlebar")),
			"missing theme selector {Theme}"
		);
	}

	assert!(Stylesheet.contains("titlebar-application-icon-dark.svg"));

	assert!(Stylesheet.contains("titlebar-application-icon-light.svg"));

	assert!(Stylesheet.contains("background-size: 16px"));

	assert!(
		!Stylesheet.contains("-webkit-app-region")
			&& !Stylesheet.contains("data-tauri-drag-region"),
		"the titlebar stylesheet must not alter the drag region"
	);

	let Second = Files(&Root, false);

	assert_eq!(Second.Written.len(), 0, "repeat run is a no-op");

	assert_eq!(Second.Unchanged, 3);
}

use std::path::Path;

use crate::Rewrite::Pass::Icon::Files::Fn as Files;
