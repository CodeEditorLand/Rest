//! # Rewrite::Pass::Search::Tests::search_provider_variant_owner: the Node server and server-served routes keep the upstream search service; the pass neither rewrites nor accepts a stale Land shim on them

/// The Node server and server-served routes keep the upstream search service;
/// the pass neither rewrites nor accepts a stale Land shim on them, and the
/// extension-host-only flavours serve no workbench module.
#[test]
fn search_provider_variant_owner_keeps_stock_server_services() {
	let Dir = std::env::temp_dir()
		.join(format!("rest-search-owner-{}", std::process::id()));

	let Browser =
		Dir.join("vs/workbench/services/search/browser/searchService.js");

	let Electron = Dir
		.join("vs/workbench/services/search/electron-browser/searchService.js");

	std::fs::create_dir_all(Browser.parent().expect("parent")).expect("mkdir");

	std::fs::create_dir_all(Electron.parent().expect("parent")).expect("mkdir");

	std::fs::write(&Browser, BrowserOriginal()).expect("write");

	std::fs::write(&Electron, Original()).expect("write");

	for Owner in [ServiceOwner::StockUpstream, ServiceOwner::NoWorkbench] {
		let Result = Apply(&Dir, Owner);

		assert_eq!(Result.Written.len(), 0, "{Owner:?} rewrites nothing");

		assert!(
			Result.Refused.is_empty(),
			"{Owner:?} refuses nothing on a stock tree"
		);

		assert_eq!(
			std::fs::read_to_string(&Browser).expect("read browser"),
			BrowserOriginal(),
			"{Owner:?} keeps the upstream RemoteSearchService bytes"
		);

		assert_eq!(
			std::fs::read_to_string(&Electron).expect("read electron"),
			Original(),
			"{Owner:?} keeps the upstream SearchService bytes"
		);
	}

	assert_eq!(
		Apply(&Dir, ServiceOwner::LandHost).Written.len(),
		2,
		"the Land host rewrites both registrations"
	);

	let Result = Apply(&Dir, ServiceOwner::StockUpstream);

	assert_eq!(Result.Written.len(), 0, "a stock server never rewrites");

	assert_eq!(
		Result.Refused.len(),
		2,
		"a stock server refuses a tree that still carries the Land search shim"
	);

	assert!(
		Result.Refused.iter().all(|Each| {
			Each.contains("non-LandHost") && Each.contains("Clean")
		}),
		"the refusal names the variant rule and the Clean rebuild"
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
	Rewrite::Pass::Search::{Files::Apply, Original::Fn as Original},
};
