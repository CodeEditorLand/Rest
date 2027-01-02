//! # Substitute::Contract::Service::ExtensionGalleryService: `ExtensionGalleryService` replaced by the Mountain-backed provider

/// `ExtensionGalleryService` replaced by the Mountain-backed provider.
///
/// `CELGalleryService.js` extends the upstream class copied beside it to
/// `CELNativeExtensionGalleryService.js`; search, query, download, manifest
/// and control-manifest calls go to Mountain's `extensions:*` handlers, and
/// the upstream helper functions are re-exported from the native copy so the
/// workbench subclass and every importer keep working. This is not a no-op
/// stub: Land reaches the gallery through Mountain, not through a direct
/// marketplace request.
pub fn Fn() -> Type::Substitution::TypeSubstitution {
	Type::Substitution::TypeSubstitution {
		Exports: vec![
			Type::ExportBinding::TypeExportBinding {
				Original: "AbstractExtensionGalleryService".to_string(),

				Replacement: "AbstractExtensionGalleryService".to_string(),
			},
			Type::ExportBinding::TypeExportBinding {
				Original: "ExtensionGalleryService".to_string(),

				Replacement: "ExtensionGalleryService".to_string(),
			},
			Type::ExportBinding::TypeExportBinding {
				Original: "ExtensionGalleryServiceWithNoStorageService"
					.to_string(),

				Replacement: "ExtensionGalleryServiceWithNoStorageService"
					.to_string(),
			},
			Type::ExportBinding::TypeExportBinding {
				Original: "getBlockingInfo".to_string(),

				Replacement: "getBlockingInfo".to_string(),
			},
			Type::ExportBinding::TypeExportBinding {
				Original: "sortExtensionVersions".to_string(),

				Replacement: "sortExtensionVersions".to_string(),
			},
			Type::ExportBinding::TypeExportBinding {
				Original: "filterLatestExtensionVersionsForTargetPlatform"
					.to_string(),

				Replacement: "filterLatestExtensionVersionsForTargetPlatform"
					.to_string(),
			},
			Type::ExportBinding::TypeExportBinding {
				Original: "getGalleryLinkTemplate".to_string(),

				Replacement: "getGalleryLinkTemplate".to_string(),
			},
		],

		Identity: "Rest.ExtensionGalleryService".to_string(),

		IncludeDefault: false,

		OriginalModule: "vs/platform/extensionManagement/common/\
		                extensionGalleryService.js"
			.to_string(),

		ProviderModule: "vs/platform/extensionManagement/common/\
		                CELGalleryService.js"
			.to_string(),

		Service: "extensionGalleryService",

		Surface: Type::Surface::TypeSurfaceEnum::Export,
	}
}

use crate::Substitute::Type;
