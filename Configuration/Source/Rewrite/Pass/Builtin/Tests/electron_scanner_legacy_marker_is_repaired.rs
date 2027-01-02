//! # Rewrite::Pass::Builtin::Tests::electron_scanner_legacy_marker_is_repaired: an electron scanner carrying the plain-comment marker is repaired, not doubled

/// An electron scanner carrying the plain-comment marker is repaired, not
/// doubled.
#[test]
fn electron_scanner_legacy_marker_is_repaired() {
	let Dir = std::env::temp_dir().join(format!(
		"rest-builtin-rewrite-electron-legacy-{}",
		std::process::id()
	));

	let Path = Dir.join(
			"vs/workbench/services/extensions/electron-browser/extensionsScannerService.js",
		);

	let _ = std::fs::remove_dir_all(&Dir);

	std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

	std::fs::write(
			&Path,

			format!(
				"{ElectronImportAnchor}let ExtensionsScannerService = class {{}};\n{ElectronExportAnchor}\n{ElectronMarker_Legacy}\nconst stale = true;\n"
			),
		)
		.unwrap();

	assert_eq!(
		Files(&Dir, false).Written.len(),
		1,
		"first run repairs the wrapper"
	);

	let Text = std::fs::read_to_string(&Path).unwrap();

	assert!(Text.contains(ElectronMarker));

	assert!(!Text.contains(ElectronMarker_Legacy));

	assert!(!Text.contains("const stale = true;"));

	let Second = Files(&Dir, false);

	assert_eq!(Second.Written.len(), 0, "second run is a no-op");

	assert_eq!(Second.Unchanged, 1);

	let _ = std::fs::remove_dir_all(&Dir);
}

use std::path::{Path, PathBuf};

use crate::Rewrite::Pass::Builtin::{
	Constants::{
		ElectronExportAnchor::Const as ElectronExportAnchor,
		ElectronImportAnchor::Const as ElectronImportAnchor,
		ElectronMarker::Const as ElectronMarker,
		ElectronMarker_Legacy::Const as ElectronMarker_Legacy,
	},
	Result::Files::Fn as Files,
};
