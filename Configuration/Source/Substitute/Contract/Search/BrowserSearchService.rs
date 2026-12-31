//! # Substitute::Contract::Search::BrowserSearchService

/// The browser `RemoteSearchService` declared for the same provider.
///
/// `Rewrite::Pass::Search` rewrites the browser module
/// (`vs/workbench/services/search/browser/searchService.js`) with the same
/// compiled `Rewrite/Search/Service.ts` shim as the electron-browser module,
/// so the web workbench (Static, Server, IPC, Tauri and embedded flavours)
/// registers the Mountain-backed provider instead of the upstream web-worker
/// and File System Access provider. The compiled `OwnerGate` refuses the stock
/// ext-host provider registration for `file` file/text search, so Mountain's
/// Rust search host boundary is the single owner across all flavours. Rest ships no
/// `CELSearchService.js`, so
/// `Substitute::Install` does not apply this registration contract.
pub fn Fn() -> Type::Substitution::TypeSubstitution {
	Type::Substitution::TypeSubstitution {
		Exports:SearchBindings(),

		Identity:"Rest.BrowserSearchService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/workbench/services/search/browser/searchService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/search/common/CELSearchService.\
		                js"
		.to_string(),

		Service:"searchService",

		Surface:Type::Surface::TypeSurfaceEnum::Export,
	}
}

use crate::Substitute::{
	Contract::Search::SearchBindings::Fn as SearchBindings,
	Type,
};
