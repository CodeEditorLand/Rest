//! # Rewrite::Pass::Search::Tests::search_provider_rewritten_once: on the Land host the pass rewrites once, then reports the module unchanged

/// On the Land host the pass rewrites once, then reports the module unchanged.
#[test]
fn search_provider_rewritten_once() {
	let Dir = std::env::temp_dir()
		.join(format!("rest-search-rewrite-{}", std::process::id()));

	let Path = Dir
		.join("vs/workbench/services/search/electron-browser/searchService.js");

	std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

	std::fs::write(&Path, Original()).expect("write");

	assert_eq!(
		Apply(&Dir, ServiceOwner::LandHost).Written.len(),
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

	assert!(
		Text.contains("LandSearchProvider")
			&& Text.contains("registerSearchResultProvider")
			&& Text.contains("sky://search/progress")
			&& Text.contains("__LAND_HOST__"),
		"Mountain provider is the single file/text owner with progress subscription"
	);

	assert!(
		!Text.contains("NativeExtensionHostOwnsSearch")
			&& !Text.contains("__LAND_EXTHOST_NATIVE_RPC__"),
		"no parallel stock ext-host ownership fallback remains in the search service"
	);

	let Second = Apply(&Dir, ServiceOwner::LandHost);

	assert_eq!(Second.Written.len(), 0, "second pass is a no-op");

	assert_eq!(Second.Unchanged, 1);

	let _ = std::fs::remove_dir_all(&Dir);
}

use std::path::{Path, PathBuf};

use crate::{
	Flavor::ServiceOwner::ServiceOwner,
	Rewrite::Pass::Search::{
		Files::Apply,
		Marker::Const as Marker,
		Original::Fn as Original,
	},
};
