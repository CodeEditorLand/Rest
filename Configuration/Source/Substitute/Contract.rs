//! # Substitute::Contract: the substitution contracts as typed data
//!
//! ## What this is
//!
//! The substitution contracts already present in the TypeScript pipeline, as
//! typed data:
//! `Replace/Electron/IPC/Service.ts` and `Replace/Shared/Process.ts`.
//!
//! ## Why it exists
//!
//! These two plugins declared a `Substitution` constant and then called
//! `Materialize` on it. The constant is the architecture; the plugin wrapper
//! was only the way esbuild was told about it. Moving the constants here lets
//! Rest materialise them without a per-service TypeScript file, and gives the
//! remaining replacements one place to land.
//!
//! ## What it refuses
//!
//! - A guessed provider: every module path below is the one the contract
//!   declared.
//! - A default export that was not declared: `IncludeDefault` is per contract,
//!   not a default of the registry.
//! - A silent ordering claim: `Registry` is a list, and the caller decides
//!   which contracts a product enables.

use super::Type;

/// `ElectronIPCMainProcessService` replaced by the Tauri-backed provider.
pub fn ElectronIPCMainProcessService() -> Type::Substitution {
	Type::Substitution {
		Identity:"Rest.ElectronIPCMainProcessService".to_string(),

		Service:"mainProcessService",

		OriginalModule:"vs/platform/ipc/electron-browser/mainProcessService.js"
			.to_string(),

		ProviderModule:"vs/platform/ipc/electron-browser/\
		                TauriMainProcessService.js"
			.to_string(),

		Exports:vec![Type::ExportBinding {
			Original:"ElectronIPCMainProcessService".to_string(),

			Replacement:"TauriMainProcessService".to_string(),
		}],

		Surface:Type::Surface::Export,

		IncludeDefault:false,
	}
}

/// `SharedProcessService` replaced by the Tauri-backed shim.
pub fn SharedProcessService() -> Type::Substitution {
	Type::Substitution {
		Identity:"Rest.SharedProcessService".to_string(),

		Service:"sharedProcessService",

		OriginalModule:"vs/workbench/services/sharedProcess/electron-browser/\
		                sharedProcessService.js"
			.to_string(),

		ProviderModule:"vs/platform/ipc/electron-browser/\
		                CELSharedProcessService.js"
			.to_string(),

		Exports:vec![Type::ExportBinding {
			Original:"SharedProcessService".to_string(),

			Replacement:"SharedProcessService".to_string(),
		}],

		Surface:Type::Surface::Export,

		IncludeDefault:true,
	}
}

/// `TelemetryService` replaced by the no-op stub.
pub fn TelemetryService() -> Type::Substitution {
	Type::Substitution {
		Identity:"Rest.TelemetryService".to_string(),

		Service:"telemetryService",

		OriginalModule:"vs/platform/telemetry/common/telemetryService.js"
			.to_string(),

		ProviderModule:"vs/platform/telemetry/common/CELNullTelemetryService.\
		                js"
		.to_string(),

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

		Surface:Type::Surface::Export,

		IncludeDefault:true,
	}
}

/// `UpdateService` replaced by the never-update stub.
pub fn UpdateService() -> Type::Substitution {
	Type::Substitution {
		Identity:"Rest.UpdateService".to_string(),

		Service:"updateService",

		OriginalModule:"vs/platform/update/common/updateService.js".to_string(),

		ProviderModule:"vs/platform/update/common/CELNullUpdateService.js"
			.to_string(),

		Exports:UpdateBindings(),

		Surface:Type::Surface::Export,

		IncludeDefault:true,
	}
}

/// `AbstractUpdateService`, the base class the update service extends,
/// replaced by the same stub.
pub fn AbstractUpdateService() -> Type::Substitution {
	Type::Substitution {
		Identity:"Rest.AbstractUpdateService".to_string(),

		Service:"abstractUpdateService",

		OriginalModule:"vs/platform/update/common/abstractUpdateService.js"
			.to_string(),

		ProviderModule:"vs/platform/update/common/CELNullUpdateService.js"
			.to_string(),

		Exports:UpdateBindings(),

		Surface:Type::Surface::Export,

		IncludeDefault:true,
	}
}

/// `ExtensionGalleryService` replaced by the no-op stub; Land does not talk to
/// the marketplace.
pub fn ExtensionGalleryService() -> Type::Substitution {
	Type::Substitution {
		Identity:"Rest.ExtensionGalleryService".to_string(),

		Service:"extensionGalleryService",

		OriginalModule:"vs/platform/extensionManagement/common/\
		                extensionGalleryService.js"
			.to_string(),

		ProviderModule:"vs/platform/extensionManagement/common/\
		                CELNullExtensionGalleryService.js"
			.to_string(),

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

		Surface:Type::Surface::Export,

		IncludeDefault:true,
	}
}

/// The electron-browser `RemoteSearchService`, replaced by the
/// Mountain-backed provider.
pub fn SearchService() -> Type::Substitution {
	Type::Substitution {
		Identity:"Rest.SearchService".to_string(),

		Service:"searchService",

		OriginalModule:"vs/workbench/services/search/electron-browser/\
		                searchService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/search/common/CELSearchService.\
		                js"
		.to_string(),

		Exports:SearchBindings(),

		Surface:Type::Surface::Registration,

		IncludeDefault:false,
	}
}

/// The browser `RemoteSearchService`, replaced by the same provider.
pub fn BrowserSearchService() -> Type::Substitution {
	Type::Substitution {
		Identity:"Rest.BrowserSearchService".to_string(),

		Service:"searchService",

		OriginalModule:"vs/workbench/services/search/browser/searchService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/search/common/CELSearchService.\
		                js"
		.to_string(),

		Exports:SearchBindings(),

		Surface:Type::Surface::Export,

		IncludeDefault:false,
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
		Identity:"Rest.ExtensionScannerService".to_string(),

		Service:"IExtensionsScannerService",

		OriginalModule:"vs/workbench/services/extensions/electron-browser/\
		                extensionsScannerService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/extensions/common/\
		                CELExtensionsScannerService.js"
			.to_string(),

		Exports:ScannerBindings(),

		Surface:Type::Surface::Export,

		IncludeDefault:false,
	}
}

/// The browser extension scanner, replaced by the same provider.
pub fn BrowserExtensionScannerService() -> Type::Substitution {
	Type::Substitution {
		Identity:"Rest.BrowserExtensionScannerService".to_string(),

		Service:"IExtensionsScannerService",

		OriginalModule:"vs/workbench/services/extensions/browser/\
		                extensionsScannerService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/extensions/common/\
		                CELExtensionsScannerService.js"
			.to_string(),

		Exports:ScannerBindings(),

		Surface:Type::Surface::Export,

		IncludeDefault:false,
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

/// Every contract moved so far.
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
/// would be a guess: the audit records the two update contracts as that case.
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
