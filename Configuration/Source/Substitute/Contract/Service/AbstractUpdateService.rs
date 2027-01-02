//! # Substitute::Contract::Service::AbstractUpdateService: the browser workbench update service, replaced by the same Mountain-backed provider on a `LandHost` build only

/// The browser workbench update service, replaced by the same Mountain-backed
/// provider on a `LandHost` build only (`Flavor::ServiceOwner::Of_Process`:
/// the Tauri-rendered workbench); the Node server, the server-served `Remote`
/// and `Headless` routes and the Browser/Node shells keep the upstream
/// `BrowserUpdateService`.
///
/// The name is kept from the older contract that targeted
/// `vs/platform/update/common/abstractUpdateService.js`; that module is not in
/// the pinned tree. The real browser registration surface is
/// `vs/workbench/services/update/browser/updateService.js`.
pub fn Fn() -> Type::Substitution::TypeSubstitution {
	Type::Substitution::TypeSubstitution {
		Exports: Vec::new(),

		Identity: "Rest.AbstractUpdateService".to_string(),

		IncludeDefault: false,

		OriginalModule: "vs/workbench/services/update/browser/\
		                updateService.js"
			.to_string(),

		ProviderModule: "vs/workbench/services/update/common/\
		                CELUpdateService.js"
			.to_string(),

		Service: "updateService",

		Surface: Type::Surface::TypeSurfaceEnum::Registration,
	}
}

use crate::Substitute::Type;
