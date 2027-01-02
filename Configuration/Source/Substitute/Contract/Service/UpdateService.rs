//! # Substitute::Contract::Service::UpdateService: the desktop workbench update service, replaced by the Mountain-backed provider

/// The desktop workbench update service, replaced by the Mountain-backed
/// provider.
///
/// The upstream module is a registration surface (it registers the update
/// channel client and exports nothing), so `Substitute::Install` writes the
/// provider itself over it on a `LandHost` build only
/// (`Flavor::ServiceOwner::Of_Process`: the Tauri-rendered workbench); the Node
/// server, the server-served `Remote`/`Headless` routes and the Browser/Node
/// shells keep the upstream registration. `CELUpdateService.js` calls
/// Mountain's `update:*` handlers and emits `onStateChange` itself. This is not
/// a never-update stub: an explicit check always asks Mountain and a failed
/// check is reported as an error state, never as "latest".
pub fn Fn() -> Type::Substitution::TypeSubstitution {
	Type::Substitution::TypeSubstitution {
		Exports: Vec::new(),

		Identity: "Rest.UpdateService".to_string(),

		IncludeDefault: false,

		OriginalModule: "vs/workbench/services/update/electron-browser/\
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
