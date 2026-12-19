//! # Substitute::Contract: the substitution contracts as typed data
//!
//! ## Contract
//!
//! - `ElectronIPCMainProcessService() -> Type::Substitution` and sibling
//!   constructors: one contract per replaced upstream service, each naming its
//!   original module, provider module, exports, `Service` token and `Surface`.
//! - `Registry() -> Vec<Type::Substitution>`: every contract in this module, in
//!   the order they are listed.
//! - `Witness(<EditorRoot>) -> Vec<(String, bool)>`: whether each contract's
//!   original module exists under `src/vs/` as `.ts` or `.js`.
//! - `ForService(<Token>) -> Vec<Type::Substitution>`: the contracts whose
//!   `Service` token equals `<Token>`.
//! - `MUST NOT` guess a provider or a default export: every module path and
//!   `IncludeDefault` is the value the contract declares.
//! - `MUST NOT` order the contracts: `Registry` is a list and the caller
//!   chooses which contracts a product enables.
//!
//! ## Limits
//!
//! - Does not select or materialise a contract: `Select` and `Materialize` own
//!   those operations.
//! - `Witness` checks file existence only, not module content; an absent
//!   original module is not evidence about the upstream revision.

use super::Type;

/// `ElectronIPCMainProcessService` replaced by the Tauri-backed provider.
pub fn ElectronIPCMainProcessService() -> Type::Substitution {
	Type::Substitution {
		Exports:vec![Type::ExportBinding {
			Original:"ElectronIPCMainProcessService".to_string(),

			Replacement:"TauriMainProcessService".to_string(),
		}],

		Identity:"Rest.ElectronIPCMainProcessService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/platform/ipc/electron-browser/mainProcessService.js"
			.to_string(),

		ProviderModule:"vs/platform/ipc/electron-browser/\
		                TauriMainProcessService.js"
			.to_string(),

		Service:"mainProcessService",

		Surface:Type::Surface::Export,
	}
}

/// `SharedProcessService` replaced by the Tauri-backed shim.
pub fn SharedProcessService() -> Type::Substitution {
	Type::Substitution {
		Exports:vec![Type::ExportBinding {
			Original:"SharedProcessService".to_string(),

			Replacement:"SharedProcessService".to_string(),
		}],

		Identity:"Rest.SharedProcessService".to_string(),

		IncludeDefault:true,

		OriginalModule:"vs/workbench/services/sharedProcess/electron-browser/\
		                sharedProcessService.js"
			.to_string(),

		ProviderModule:"vs/platform/ipc/electron-browser/\
		                CELSharedProcessService.js"
			.to_string(),

		Service:"sharedProcessService",

		Surface:Type::Surface::Export,
	}
}

/// `TelemetryService` replaced by the no-op stub.
pub fn TelemetryService() -> Type::Substitution {
	Type::Substitution {
		Exports:vec![
			Type::ExportBinding {
				Original:"TelemetryService".to_string(),

				Replacement:"TelemetryService".to_string(),
			},
			Type::ExportBinding {
				Original:"TelemetryService_default".to_string(),

				Replacement:"TelemetryService_default".to_string(),
			},
		],

		Identity:"Rest.TelemetryService".to_string(),

		IncludeDefault:true,

		OriginalModule:"vs/platform/telemetry/common/telemetryService.js"
			.to_string(),

		ProviderModule:"vs/platform/telemetry/common/CELNullTelemetryService.\
		                js"
		.to_string(),

		Service:"telemetryService",

		Surface:Type::Surface::Export,
	}
}

/// `UpdateService` replaced by the never-update stub.
pub fn UpdateService() -> Type::Substitution {
	Type::Substitution {
		Exports:UpdateBindings(),

		Identity:"Rest.UpdateService".to_string(),

		IncludeDefault:true,

		OriginalModule:"vs/platform/update/common/updateService.js".to_string(),

		ProviderModule:"vs/platform/update/common/CELNullUpdateService.js"
			.to_string(),

		Service:"updateService",

		Surface:Type::Surface::Export,
	}
}

/// `AbstractUpdateService`, the base class the update service extends,
/// replaced by the same stub.
pub fn AbstractUpdateService() -> Type::Substitution {
	Type::Substitution {
		Exports:UpdateBindings(),

		Identity:"Rest.AbstractUpdateService".to_string(),

		IncludeDefault:true,

		OriginalModule:"vs/platform/update/common/abstractUpdateService.js"
			.to_string(),

		ProviderModule:"vs/platform/update/common/CELNullUpdateService.js"
			.to_string(),

		Service:"abstractUpdateService",

		Surface:Type::Surface::Export,
	}
}

/// `ExtensionGalleryService` replaced by the no-op stub; Land does not talk to
/// the marketplace.
pub fn ExtensionGalleryService() -> Type::Substitution {
	Type::Substitution {
		Exports:vec![
			Type::ExportBinding {
				Original:"ExtensionGalleryService".to_string(),

				Replacement:"ExtensionGalleryService".to_string(),
			},
			Type::ExportBinding {
				Original:"AbstractExtensionGalleryService".to_string(),

				Replacement:"AbstractExtensionGalleryService".to_string(),
			},
			Type::ExportBinding {
				Original:"ExtensionGalleryService_default".to_string(),

				Replacement:"ExtensionGalleryService_default".to_string(),
			},
		],

		Identity:"Rest.ExtensionGalleryService".to_string(),

		IncludeDefault:true,

		OriginalModule:"vs/platform/extensionManagement/common/\
		                extensionGalleryService.js"
			.to_string(),

		ProviderModule:"vs/platform/extensionManagement/common/\
		                CELNullExtensionGalleryService.js"
			.to_string(),

		Service:"extensionGalleryService",

		Surface:Type::Surface::Export,
	}
}

/// The electron-browser `RemoteSearchService`, replaced by the
/// Mountain-backed provider.
pub fn SearchService() -> Type::Substitution {
	Type::Substitution {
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

		Surface:Type::Surface::Registration,
	}
}

/// The browser `RemoteSearchService`, replaced by the same provider.
pub fn BrowserSearchService() -> Type::Substitution {
	Type::Substitution {
		Exports:SearchBindings(),

		Identity:"Rest.BrowserSearchService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/workbench/services/search/browser/searchService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/search/common/CELSearchService.\
		                js"
		.to_string(),

		Service:"searchService",

		Surface:Type::Surface::Export,
	}
}

/// The names the update stub forwards, shared by both update contracts.
fn UpdateBindings() -> Vec<Type::ExportBinding> {
	vec![
		Type::ExportBinding {
			Original:"UpdateService".to_string(),

			Replacement:"UpdateService".to_string(),
		},
		Type::ExportBinding {
			Original:"AbstractUpdateService".to_string(),

			Replacement:"AbstractUpdateService".to_string(),
		},
		Type::ExportBinding {
			Original:"UpdateService_default".to_string(),

			Replacement:"UpdateService_default".to_string(),
		},
	]
}

/// The names the search provider forwards, shared by both variants.
fn SearchBindings() -> Vec<Type::ExportBinding> {
	vec![
		Type::ExportBinding {
			Original:"RemoteSearchService".to_string(),

			Replacement:"RemoteSearchService".to_string(),
		},
		Type::ExportBinding {
			Original:"LocalFileSearchWorkerClient".to_string(),

			Replacement:"LocalFileSearchWorkerClient".to_string(),
		},
	]
}

/// The electron-browser extension scanner, replaced by the common
/// Mountain-backed provider.
pub fn ExtensionScannerService() -> Type::Substitution {
	Type::Substitution {
		Exports:ScannerBindings(),

		Identity:"Rest.ExtensionScannerService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/workbench/services/extensions/electron-browser/\
		                extensionsScannerService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/extensions/common/\
		                CELExtensionsScannerService.js"
			.to_string(),

		Service:"IExtensionsScannerService",

		Surface:Type::Surface::Export,
	}
}

/// The browser extension scanner, replaced by the same provider.
pub fn BrowserExtensionScannerService() -> Type::Substitution {
	Type::Substitution {
		Exports:ScannerBindings(),

		Identity:"Rest.BrowserExtensionScannerService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/workbench/services/extensions/browser/\
		                extensionsScannerService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/extensions/common/\
		                CELExtensionsScannerService.js"
			.to_string(),

		Service:"IExtensionsScannerService",

		Surface:Type::Surface::Export,
	}
}

/// The names the scanner provider forwards, shared by both variants.
fn ScannerBindings() -> Vec<Type::ExportBinding> {
	vec![
		Type::ExportBinding {
			Original:"ExtensionsScannerService".to_string(),

			Replacement:"ExtensionsScannerService".to_string(),
		},
		Type::ExportBinding {
			Original:"IExtensionsScannerService".to_string(),

			Replacement:"IExtensionsScannerService".to_string(),
		},
	]
}

/// Every contract in this module, in the order they are listed.
pub fn Registry() -> Vec<Type::Substitution> {
	vec![
		ElectronIPCMainProcessService(),
		SharedProcessService(),
		TelemetryService(),
		UpdateService(),
		AbstractUpdateService(),
		ExtensionGalleryService(),
		SearchService(),
		BrowserSearchService(),
		ExtensionScannerService(),
		BrowserExtensionScannerService(),
	]
}

/// Whether each contract's original module exists in a pinned source tree.
///
/// The contracts name modules by their **runtime** path. The pinned tree holds
/// TypeScript sources, so `vs/x/y.js` is looked for as `src/vs/x/y.ts` and then
/// as `src/vs/x/y.js`. A contract whose original module is absent is not
/// evidence about the current upstream revision, and retargeting it by basename
/// would be a guess.
pub fn Witness(EditorRoot:&std::path::Path) -> Vec<(String, bool)> {
	let mut Verdict:Vec<(String, bool)> = Vec::new();

	for Each in Registry() {
		let Relative = Each.OriginalModule.trim_start_matches("vs/");

		let TypeScript = EditorRoot
			.join("src")
			.join("vs")
			.join(format!("{}.ts", Relative.trim_end_matches(".js")));

		let JavaScript = EditorRoot.join("src").join(&Each.OriginalModule);

		let Present = TypeScript.exists() || JavaScript.exists();

		Verdict.push((Each.Identity.clone(), Present));
	}

	Verdict
}

/// The contracts about one service token.
///
/// Selection by service identity, not by module path: a token with two
/// contexts (desktop and browser search) returns both, and a caller chooses
/// between them by surface rather than by filename.
pub fn ForService(Token:&str) -> Vec<Type::Substitution> {
	Registry().into_iter().filter(|Each| Each.Service == Token).collect()
}
