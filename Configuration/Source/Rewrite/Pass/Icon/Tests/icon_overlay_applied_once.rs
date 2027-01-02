//! # Rewrite::Pass::Icon::Tests::icon_overlay_applied_once: the pass overlays the prepared icon once, then reports the tree unchanged

/// The pass overlays the prepared icon once, then reports the tree unchanged.
#[test]
fn icon_overlay_applied_once() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path().join("Microsoft/VSCode/out");

	let Target = Root.join("vs/workbench/browser/media/code-icon.svg");

	let Prepared = Directory.path().join("Icon/code-icon.svg");

	std::fs::create_dir_all(Target.parent().unwrap()).unwrap();

	std::fs::create_dir_all(Prepared.parent().unwrap()).unwrap();

	std::fs::write(&Target, "<svg id=\"upstream\"/>").unwrap();

	std::fs::write(&Prepared, "<svg id=\"land\"/>").unwrap();

	let First = Files(&Root, false);

	assert_eq!(
		First.Written.len(),
		2,
		"first run overlays the icon and emits the titlebar stylesheet"
	);

	assert_eq!(First.Unchanged, 0);

	assert_eq!(
		std::fs::read_to_string(&Target).unwrap(),
		"<svg id=\"land\"/>",
		"the compiled-tree icon carries the prepared bytes"
	);

	let Second = Files(&Root, false);

	assert_eq!(Second.Written.len(), 0, "second run is a no-op");

	assert_eq!(Second.Unchanged, 2);

	let _ = std::fs::remove_file(&Prepared);

	let Third = Files(&Root, false);

	assert_eq!(Third.Written.len(), 0, "an absent prepared icon is skipped");

	assert_eq!(
		Third.Unchanged, 1,
		"the titlebar stylesheet is still unchanged"
	);

	assert_eq!(
		std::fs::read_to_string(&Target).unwrap(),
		"<svg id=\"land\"/>",
		"a missing prepared icon leaves the tree unchanged"
	);
}

use std::path::Path;

use crate::Rewrite::Pass::Icon::Files::Fn as Files;
