//! # Rewrite::Pass::Builtin::Tests::electron_scanner_rewritten_once


	/// The electron scanner gets the manifest fallback once, after its class.
	#[test]
	fn electron_scanner_rewritten_once() {
		let Dir = std::env::temp_dir().join(format!(
			"rest-builtin-rewrite-electron-{}",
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
				"{ElectronImportAnchor}let ExtensionsScannerService = class {{}};\n{ElectronExportAnchor}registerSingleton();\n"
			),
		)
		.unwrap();

		assert_eq!(
			Files(&Dir, false).Written.len(),
			1,
			"first run rewrites the electron scanner"
		);

		let Text = std::fs::read_to_string(&Path).unwrap();

		assert!(Text.contains(ElectronMarker));

		assert!(Text.contains("scanSystemExtensions"));

		assert!(
			Text.find(ElectronMarker).unwrap()
				> Text.find("let ExtensionsScannerService = class").unwrap(),
			"the patch lands after the class binding"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second run is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}

use std::path::Path;
use std::path::PathBuf;
use crate::Rewrite::Pass::Builtin::Result::Files::Fn as Files;
use crate::Rewrite::Pass::Builtin::Constants::ElectronMarker::Const as ElectronMarker;
use crate::Rewrite::Pass::Builtin::Constants::ElectronImportAnchor::Const as ElectronImportAnchor;
use crate::Rewrite::Pass::Builtin::Constants::ElectronExportAnchor::Const as ElectronExportAnchor;
