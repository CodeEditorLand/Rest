//! # Rewrite::Pass::ExtHostShim::Tests::save_participant_rewritten_once


	/// The pass rewrites once, then reports the module unchanged.
	#[test]
	fn save_participant_rewritten_once() {
		let Dir = std::env::temp_dir()
			.join(format!("rest-exthost-shim-rewrite-{}", std::process::id()));

		let Path =
			Dir.join("vs/workbench/api/browser/mainThreadSaveParticipant.js");

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(&Path, Original).expect("write");

		assert_eq!(
			Files(&Dir, false).Written.len(),
			1,
			"first pass writes the module"
		);

		let Text = std::fs::read_to_string(&Path).expect("read");

		assert!(Text.contains(Marker), "marker present");

		assert!(
			Text.contains("globalThis.__LAND_EXTHOST_SHIM__"),
			"shim guard present"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second pass is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}

use std::path::Path;
use std::path::PathBuf;
use crate::Rewrite::Pass::ExtHostShim::Marker::Const as Marker;
use crate::Rewrite::Pass::ExtHostShim::Original::Const as Original;
use crate::Rewrite::Pass::ExtHostShim::Files::Fn as Files;
