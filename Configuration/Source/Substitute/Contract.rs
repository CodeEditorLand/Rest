//! # Substitute::Contract: the substitution contracts as typed data
//!
//! ## Contract
//!
//! - `ElectronIPCMainProcessService() -> Type::Substitution` and sibling
//!   constructors: one contract per replaced upstream service, each naming its
//!   original module, provider module, exports, `Service` token and `Surface`.
//! - `Registry() -> Vec<Type::Substitution>`: every contract in this module, in
//!   the order they are listed.
//! - `Realised() -> Vec<Type::Substitution>`: the contracts Rest ships a real
//!   provider for and `Substitute::Install` places - telemetry, both workbench
//!   update variants and the extension gallery.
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

/// `ElectronIPCMainProcessService` declared for the Tauri-backed provider.
///
/// The upstream class constructs an `IPCElectronClient`, which imports
/// `ipcRenderer` from `vs/base/parts/sandbox/electron-browser/globals.js`
/// (`window.vscode.ipcRenderer`). `Rewrite/Polyfill/IPCRenderer` installs that
/// global and serves the `vscode:hello`/`vscode:message` binary-IPC loopback,
/// so the upstream module works unmodified and needs no provider. Rest does
/// not ship `TauriMainProcessService.js`, so `Substitute::Install` does not
/// apply this contract.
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

/// `SharedProcessService` declared for the Tauri-backed shim.
///
/// The upstream class acquires its port through
/// `window.vscode.ipcMessagePort.acquire` (`ipc.mp.js`); the IPCRenderer
/// polyfill patches that acquire for the shared-process response channel and
/// serves the MessagePort itself, so the upstream module works unmodified.
/// Rest ships no `CELSharedProcessService.js`, so `Substitute::Install` does
/// not apply this contract.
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

/// `TelemetryService` replaced by the Mountain-forwarding provider.
///
/// `CELTelemetryService.js` keeps the upstream class surface and forwards
/// enabled usage and error events to `customEndpointTelemetry:publicLog` /
/// `customEndpointTelemetry:publicLogError`; it is a no-op only when telemetry
/// is disabled. `Substitute::Install` places the provider and writes the
/// re-export.
pub fn TelemetryService() -> Type::Substitution {
	Type::Substitution {
		Exports:vec![Type::ExportBinding {
			Original:"TelemetryService".to_string(),

			Replacement:"TelemetryService".to_string(),
		}],

		Identity:"Rest.TelemetryService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/platform/telemetry/common/telemetryService.js"
			.to_string(),

		ProviderModule:"vs/platform/telemetry/common/CELTelemetryService.\
		                js"
		.to_string(),

		Service:"telemetryService",

		Surface:Type::Surface::Export,
	}
}

/// The desktop workbench update service, replaced by the Mountain-backed
/// provider.
///
/// The upstream module is a registration surface (it registers the update
/// channel client and exports nothing), so `Substitute::Install` writes the
/// provider itself over it; `CELUpdateService.js` calls Mountain's
/// `update:*` handlers and emits `onStateChange` itself. This is not a
/// never-update stub: an explicit check always asks Mountain and a failed
/// check is reported as an error state, never as "latest".
pub fn UpdateService() -> Type::Substitution {
	Type::Substitution {
		Exports:Vec::new(),

		Identity:"Rest.UpdateService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/workbench/services/update/electron-browser/\
		                updateService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/update/common/\
		                CELUpdateService.js"
			.to_string(),

		Service:"updateService",

		Surface:Type::Surface::Registration,
	}
}

/// The browser workbench update service, replaced by the same Mountain-backed
/// provider.
///
/// The name is kept from the older contract that targeted
/// `vs/platform/update/common/abstractUpdateService.js`; that module is not in
/// the pinned tree. The real browser registration surface is
/// `vs/workbench/services/update/browser/updateService.js`.
pub fn AbstractUpdateService() -> Type::Substitution {
	Type::Substitution {
		Exports:Vec::new(),

		Identity:"Rest.AbstractUpdateService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/workbench/services/update/browser/\
		                updateService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/update/common/\
		                CELUpdateService.js"
			.to_string(),

		Service:"updateService",

		Surface:Type::Surface::Registration,
	}
}

/// `ExtensionGalleryService` replaced by the Mountain-backed provider.
///
/// `CELGalleryService.js` extends the upstream class copied beside it to
/// `CELNativeExtensionGalleryService.js`; search, query, download, manifest
/// and control-manifest calls go to Mountain's `extensions:*` handlers, and
/// the upstream helper functions are re-exported from the native copy so the
/// workbench subclass and every importer keep working. This is not a no-op
/// stub: Land reaches the gallery through Mountain, not through a direct
/// marketplace request.
pub fn ExtensionGalleryService() -> Type::Substitution {
	Type::Substitution {
		Exports:vec![
			Type::ExportBinding {
				Original:"AbstractExtensionGalleryService".to_string(),

				Replacement:"AbstractExtensionGalleryService".to_string(),
			},
			Type::ExportBinding {
				Original:"ExtensionGalleryService".to_string(),

				Replacement:"ExtensionGalleryService".to_string(),
			},
			Type::ExportBinding {
				Original:"ExtensionGalleryServiceWithNoStorageService"
					.to_string(),

				Replacement:"ExtensionGalleryServiceWithNoStorageService"
					.to_string(),
			},
			Type::ExportBinding {
				Original:"getBlockingInfo".to_string(),

				Replacement:"getBlockingInfo".to_string(),
			},
			Type::ExportBinding {
				Original:"sortExtensionVersions".to_string(),

				Replacement:"sortExtensionVersions".to_string(),
			},
			Type::ExportBinding {
				Original:"filterLatestExtensionVersionsForTargetPlatform"
					.to_string(),

				Replacement:"filterLatestExtensionVersionsForTargetPlatform"
					.to_string(),
			},
			Type::ExportBinding {
				Original:"getGalleryLinkTemplate".to_string(),

				Replacement:"getGalleryLinkTemplate".to_string(),
			},
		],

		Identity:"Rest.ExtensionGalleryService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/platform/extensionManagement/common/\
		                extensionGalleryService.js"
			.to_string(),

		ProviderModule:"vs/platform/extensionManagement/common/\
		                CELGalleryService.js"
			.to_string(),

		Service:"extensionGalleryService",

		Surface:Type::Surface::Export,
	}
}

/// The electron-browser `RemoteSearchService` declared for the
/// Mountain-backed provider.
///
/// `Rewrite::Search` replaces
/// `vs/workbench/services/search/electron-browser/searchService.js` with the
/// Mountain-backed `SearchService` subclass from `Rewrite/Search/Service.ts`,
/// which registers the file and text providers and forwards cancellation by
/// correlation id. Rest ships no `CELSearchService.js`, so
/// `Substitute::Install` does not apply this registration contract.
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

/// The browser `RemoteSearchService` declared for the same provider.
///
/// `Rewrite::Search` rewrites only the electron-browser module; the browser
/// search module is not served by the desktop product, and Rest ships no
/// `CELSearchService.js`, so `Substitute::Install` does not apply it.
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

/// The electron-browser extension scanner declared for the common
/// Mountain-backed provider.
///
/// `Rewrite::Builtin` rewrites the scanner
/// (`vs/workbench/services/extensions/electron-browser/
/// extensionsScannerService.js`) so its system scan reads the shipped
/// `extensions.manifest.json`; Rest ships no `CELExtensionsScannerService.js`,
/// so `Substitute::Install` does not apply this contract.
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

/// The browser extension scanner declared for the same provider.
///
/// `Rewrite::Builtin` does not rewrite the browser scanner variant (the
/// desktop product uses the electron-browser scanner), and Rest ships no
/// `CELExtensionsScannerService.js`, so `Substitute::Install` does not apply
/// it.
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

/// The contracts Rest ships a real provider for.
///
/// The registry also declares the IPC, shared-process, search and scanner
/// replacements, but Rest places no provider module for those. They are
/// covered by other passes instead: the IPC and shared-process contracts by
/// `Rewrite/Polyfill/IPCRenderer` (the upstream modules read
/// `window.vscode.ipcRenderer` / `window.vscode.ipcMessagePort`, which the
/// polyfill installs and serves), the electron-browser search contract by
/// `Rewrite::Search`, and the electron-browser scanner contract by
/// `Rewrite::Builtin`. The browser search and browser scanner variants are not
/// rewritten (the desktop product uses the electron-browser modules). Only the
/// telemetry, update (two workbench variants) and extension-gallery services
/// below have a Mountain-backed provider compiled into Rest and placed by
/// `Substitute::Install`.
pub fn Realised() -> Vec<Type::Substitution> {
	vec![
		TelemetryService(),
		UpdateService(),
		AbstractUpdateService(),
		ExtensionGalleryService(),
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
		let TypeScript = EditorRoot.join("src").join("vs").join(format!(
			"{}.ts",
			Each.OriginalModule
				.trim_start_matches("vs/")
				.trim_end_matches(".js")
		));

		let JavaScript = EditorRoot.join("src").join(&Each.OriginalModule);

		Verdict.push((
			Each.Identity.clone(),
			TypeScript.exists() || JavaScript.exists(),
		));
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
