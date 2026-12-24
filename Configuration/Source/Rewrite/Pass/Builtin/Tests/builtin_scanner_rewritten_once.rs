//! # Rewrite::Pass::Builtin::Tests::builtin_scanner_rewritten_once

use std::path::Path;
use std::path::PathBuf;
use crate::Rewrite::Pass::Builtin::Result::Files::Fn as Files;
use crate::Rewrite::Pass::Builtin::Constants::Marker::Const as Marker;


	/// The pass rewrites once, then reports the module unchanged.
	#[test]
	fn builtin_scanner_rewritten_once() {
		let Dir = std::env::temp_dir()
			.join(format!("rest-builtin-rewrite-{}", std::process::id()));

		let Path = Dir.join(
			"vs/workbench/services/extensionManagement/browser/builtinExtensionsScannerService.js",
		);

		let _ = std::fs::remove_dir_all(&Dir);

		std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

		std::fs::write(
			&Path,

			"class X {\n\tasync scanBuiltinExtensions() {\n\t\treturn [...await Promise.all(this.builtinExtensionsPromises)];\n\t}\n}\n",
		)
		.unwrap();

		let First = Files(&Dir, false);

		assert_eq!(First.Written.len(), 1, "first run rewrites the module");

		assert_eq!(First.Unchanged, 0);

		let Text = std::fs::read_to_string(&Path).unwrap();

		assert!(
			Text.contains(Marker),
			"the rewritten method carries the marker"
		);

		assert!(
			Text.contains("extensions.manifest.json"),
			"the rewritten method fetches the manifest"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second run is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}
