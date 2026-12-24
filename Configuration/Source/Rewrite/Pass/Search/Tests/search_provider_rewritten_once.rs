//! # Rewrite::Pass::Search::Tests::search_provider_rewritten_once

use std::path::Path;
use std::path::PathBuf;
use crate::Rewrite::Pass::Search::Marker::Const as Marker;
use crate::Rewrite::Pass::Search::Original::Fn as Original;
use crate::Rewrite::Pass::Search::Files::Fn as Files;


	/// The pass rewrites once, then reports the module unchanged.
	#[test]
	fn search_provider_rewritten_once() {
		let Dir = std::env::temp_dir()
			.join(format!("rest-search-rewrite-{}", std::process::id()));

		let Path = Dir.join(
			"vs/workbench/services/search/electron-browser/searchService.js",
		);

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(&Path, Original()).expect("write");

		assert_eq!(
			Files(&Dir, false).Written.len(),
			1,
			"first pass writes the module"
		);

		let Text = std::fs::read_to_string(&Path).expect("read");

		assert!(Text.contains(Marker), "marker present");

		assert!(
			Text.contains("MountainSearchService")
				&& Text.contains("search:findInFiles")
				&& Text.contains("search:findFiles"),
			"provider registered"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second pass is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}
