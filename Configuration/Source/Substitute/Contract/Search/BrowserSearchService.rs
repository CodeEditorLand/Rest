//! # Substitute::Contract::Search::BrowserSearchService: the browser `RemoteSearchService` declared for the same provider

/// The browser `RemoteSearchService` declared for the same provider.
///
/// `Rewrite::Pass::Search` rewrites the browser module
/// (`vs/workbench/services/search/browser/searchService.js`) with the same
/// compiled `Rewrite/Search/Service.ts` shim as the electron-browser module on
/// a `LandHost` build (`Flavor::ServiceOwner::Of_Process`: the Tauri-rendered
/// Static/IPC/embedded workbench), so that workbench registers the
/// Mountain-backed provider instead of the upstream web-worker and File System
/// Access provider. The Node server, the server-served `Remote` and `Headless`
/// routes and the Browser/Node shells (`StockUpstream`) keep the upstream
/// `RemoteSearchService`; the compiled shim is never placed there and a
/// non-`LandHost` tree carrying its marker is refused. On the Land host the
/// compiled `OwnerGate` refuses the stock ext-host provider registration for
/// `file` file/text search, so Mountain's Rust search host boundary is the
/// single owner there. Rest ships no `CELSearchService.js`, so
/// `Substitute::Install` does not apply this registration contract.
pub fn Fn() -> Type::Substitution::TypeSubstitution {
	Type::Substitution::TypeSubstitution {
		Exports: SearchBindings(),

		Identity: "Rest.BrowserSearchService".to_string(),

		IncludeDefault: false,

		OriginalModule: "vs/workbench/services/search/browser/searchService.js"
			.to_string(),

		ProviderModule: "vs/workbench/services/search/common/CELSearchService.\
		                js"
		.to_string(),

		Service: "searchService",

		Surface: Type::Surface::TypeSurfaceEnum::Export,
	}
}

use crate::Substitute::{
	Contract::Search::SearchBindings::Fn as SearchBindings,
	Type,
};
