//! # Substitute::Contract::Search::SearchService

/// The electron-browser search registration declared for the Mountain-backed
/// provider.
///
/// `Rewrite::Pass::Search` replaces
/// `vs/workbench/services/search/electron-browser/searchService.js` with the
/// Mountain-backed `SearchService` subclass from `Rewrite/Search/Service.ts`,
/// and rewrites the browser `searchService.js` with the same compiled shim, so
/// both registration surfaces share one provider that registers the file and
/// text providers and forwards cancellation by correlation id. The compiled
/// shim registers the Mountain provider only when no native extension host
/// owns search (`NativeExtensionHostOwnsSearch()`); in native
/// extension-host RPC mode the stock node extension host registers the
/// `file` scheme providers through the stock renderer's `MainThreadSearch`.
/// Rest ships no
/// `CELSearchService.js`, so
/// `Substitute::Install` does not apply this registration contract.
pub fn Fn() -> Type::Substitution::Struct {
	Type::Substitution::Struct {
		Exports:SearchBindings(),

		Identity:"Rest.SearchService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/workbench/services/search/electron-browser/\
		                searchService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/search/common/CELSearchService.\
		                js"
		.to_string(),

		Service:"searchService",

		Surface:Type::Surface::Enum::Registration,
	}
}

use crate::Substitute::{
	Contract::Search::SearchBindings::Fn as SearchBindings,
	Type,
};
