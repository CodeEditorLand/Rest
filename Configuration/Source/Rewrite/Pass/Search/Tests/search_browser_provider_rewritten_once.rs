//! # Rewrite::Pass::Search::Tests::search_browser_provider_rewritten_once: on the Land host the browser search module (the web workbench registration surface) is rewritten by the same compiled shim as the

/// On the Land host the browser search module (the web workbench registration
/// surface) is rewritten by the same compiled shim as the electron-browser
/// module, once, and both variants coexist in one tree.
#[test]
fn search_browser_provider_rewritten_once() {
	let Dir = std::env::temp_dir()
		.join(format!("rest-search-browser-rewrite-{}", std::process::id()));

	let Browser =
		Dir.join("vs/workbench/services/search/browser/searchService.js");

	let Electron = Dir
		.join("vs/workbench/services/search/electron-browser/searchService.js");

	std::fs::create_dir_all(Browser.parent().expect("parent")).expect("mkdir");

	std::fs::create_dir_all(Electron.parent().expect("parent")).expect("mkdir");

	std::fs::write(&Browser, BrowserOriginal()).expect("write");

	std::fs::write(&Electron, Original()).expect("write");

	assert_eq!(
		Apply(&Dir, ServiceOwner::LandHost).Written.len(),
		2,
		"both search registrations are rewritten from one compiled shim"
	);

	for Path in [&Browser, &Electron] {
		let Text = std::fs::read_to_string(Path).expect("read");

		assert!(Text.contains(Marker), "marker present in {}", Path.display());

		assert!(
			Text.contains("MountainSearchService")
				&& Text.contains("search:findInFiles")
				&& Text.contains("search:findFiles"),
			"provider registered in {}",
			Path.display()
		);

		assert!(
			Text.contains("LandSearchProvider")
				&& Text.contains("registerSearchResultProvider")
				&& Text.contains("sky://search/progress")
				&& Text.contains("__LAND_HOST__"),
			"Mountain provider single-owner gate and progress in {}",
			Path.display()
		);

		assert!(
			!Text.contains("NativeExtensionHostOwnsSearch")
				&& !Text.contains("__LAND_EXTHOST_NATIVE_RPC__"),
			"no stock ext-host ownership fallback in {}",
			Path.display()
		);
	}

	let Second = Apply(&Dir, ServiceOwner::LandHost);

	assert_eq!(Second.Written.len(), 0, "second pass is a no-op");

	assert_eq!(Second.Unchanged, 2);

	let BrowserText = std::fs::read_to_string(&Browser).expect("read browser");

	let ElectronText =
		std::fs::read_to_string(&Electron).expect("read electron");

	assert_eq!(
		BrowserText.trim_end(),
		ElectronText.trim_end(),
		"both flavours carry the same compiled shim bytes"
	);

	let _ = std::fs::remove_dir_all(&Dir);
}

/// The upstream browser search registration shape.
fn BrowserOriginal() -> String {
	[
		"import { InstantiationType, registerSingleton } from \
		 \"../../../../platform/instantiation/common/extensions.js\";",
		"import { ISearchService } from \"../common/search.js\";",
		"import { SearchService } from \"../common/searchService.js\";",
		"export class RemoteSearchService extends SearchService {}",
		"registerSingleton(ISearchService, RemoteSearchService, \
		 InstantiationType.Delayed);",
	]
	.join("\n")
}

use crate::{
	Flavor::ServiceOwner::ServiceOwner,
	Rewrite::Pass::Search::{
		Files::Apply,
		Marker::Const as Marker,
		Original::Fn as Original,
	},
};
