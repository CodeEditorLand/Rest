//! # Substitute::Contract::Search::SearchService: the electron-browser search registration declared for the Mountain-backed provider

/// The electron-browser search registration declared for the Mountain-backed
/// provider.
///
/// `Rewrite::Pass::Search` replaces
/// `vs/workbench/services/search/electron-browser/searchService.js` with the
/// Mountain-backed `SearchService` subclass from `Rewrite/Search/Service.ts`
/// on a `LandHost` build (`Flavor::ServiceOwner::Of_Process`), and rewrites the
/// browser `searchService.js` with the same compiled shim, so both registration
/// surfaces share one provider that registers the file and text providers and
/// forwards cancellation by correlation id. The Node server, the server-served
/// `Remote` and `Headless` routes and the Browser/Node shells (`StockUpstream`)
/// keep the upstream `SearchService`/`RemoteSearchService` registrations. On
/// the Land host the compiled shim registers the Mountain `LandSearchProvider`
/// and its `OwnerGate` refuses the stock ext-host `NativeExtHostSearch`
/// provider for the same `file` file/text scheme/type, so Mountain's Rust
/// search host boundary is the single owner there; extension providers for
/// other schemes and AI text search stay stock-owned. Rest ships no
/// `CELSearchService.js`, so
/// `Substitute::Install` does not apply this registration contract.
pub fn Fn() -> Type::Substitution::TypeSubstitution {
	Type::Substitution::TypeSubstitution {
		Exports: SearchBindings(),

		Identity: "Rest.SearchService".to_string(),

		IncludeDefault: false,

		OriginalModule: "vs/workbench/services/search/electron-browser/\
		                searchService.js"
			.to_string(),

		ProviderModule: "vs/workbench/services/search/common/CELSearchService.\
		                js"
		.to_string(),

		Service: "searchService",

		Surface: Type::Surface::TypeSurfaceEnum::Registration,
	}
}

use crate::Substitute::{
	Contract::Search::SearchBindings::Fn as SearchBindings,
	Type,
};
