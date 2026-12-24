//! # Rewrite::Pass::Builtin::Tests::builtin_scanner_without_method_is_unchanged


	/// A module without the method is left unchanged.
	#[test]
	fn builtin_scanner_without_method_is_unchanged() {
		let Dir = std::env::temp_dir().join(format!(
			"rest-builtin-rewrite-absent-{}",
			std::process::id()
		));

		let Path = Dir.join(
			"vs/workbench/services/extensionManagement/browser/builtinExtensionsScannerService.js",
		);

		let _ = std::fs::remove_dir_all(&Dir);

		std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

		std::fs::write(&Path, "class X {}\n").unwrap();

		let Report = Files(&Dir, false);

		assert_eq!(Report.Written.len(), 0);

		assert_eq!(Report.Unchanged, 1);

		assert_eq!(
			std::fs::read_to_string(&Path).unwrap(),
			"class X {}\n",
			"the module is untouched"
		);

		let _ = std::fs::remove_dir_all(&Dir);
	}

use std::path::Path;
use std::path::PathBuf;
use crate::Rewrite::Pass::Builtin::Result::Report::Struct as Report;
use crate::Rewrite::Pass::Builtin::Result::Files::Fn as Files;
