//! # Rewrite::Shapes::Payload::Tests::Files_Append_Owned_Sheets_Once: the stylesheet payloads append once to owned CSS files only, and the standalone payload stylesheets are emitted once into the workbench media directory

/// The stylesheet payloads append once to owned CSS files only, and the
/// standalone payload stylesheets are emitted once into the workbench media
/// directory.
#[test]
fn Files_Append_Owned_Sheets_Once() {
	let Root = std::env::temp_dir()
		.join(format!("rest-payload-files-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Editor = Root.join("vs/editor/browser/widget/editor.css");

	let Terminal =
		Root.join("vs/workbench/contrib/terminal/browser/media/terminal.css");

	let Other = Root.join("vs/workbench/browser/media/style.css");

	for Path in [&Editor, &Terminal, &Other] {
		std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

		std::fs::write(Path, ".a { color: red; }\n").unwrap();
	}

	let First = Files(&Root, false, false);

	assert_eq!(First.Written.len(), 5);

	assert_eq!(First.Unchanged, 0);

	assert!(std::fs::read_to_string(&Editor).unwrap().contains(
		Store::Foundation::Vocabulary::Marker::Payload_Editor_GPU::Const
	));

	assert!(std::fs::read_to_string(&Terminal).unwrap().contains(
		Store::Foundation::Vocabulary::Marker::Payload_Terminal_GPU::Const
	));

	assert!(!std::fs::read_to_string(&Other).unwrap().contains(
		Store::Foundation::Vocabulary::Marker::Payload_Editor_GPU::Const
	));

	for (File, Marker) in [
		(
			"vs/workbench/browser/media/land-disable-lazy-paint.css",
			Store::Foundation::Vocabulary::Marker::Payload_Lazy_Paint::Const,
		),
		(
			"vs/workbench/browser/media/land-workbench-interactivity.css",
			Store::Foundation::Vocabulary::Marker::Payload_Interactivity::Const,
		),
		(
			"vs/workbench/browser/media/land-mac-titlebar-offset.css",
			Store::Foundation::Vocabulary::Marker::Payload_Mac_Titlebar::Const,
		),
	] {
		assert!(
			std::fs::read_to_string(Root.join(File)).unwrap().contains(Marker),
			"{File} carries its marker"
		);
	}

	let Second = Files(&Root, false, false);

	assert_eq!(Second.Written.len(), 0);

	assert_eq!(Second.Unchanged, 5);

	// `DisableUIFixes` skips the two UI stylesheets but keeps the macOS
	// titlebar offset sheet, which is wire-level geometry rather than a UI
	// restyle.
	let Skipped = Files(&Root, false, true);

	assert_eq!(Skipped.Written.len(), 0);

	assert_eq!(Skipped.Unchanged, 1);

	assert_eq!(Files(&Root, true, false).Written.len(), 0);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Apply::Files::Fn as Files,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
