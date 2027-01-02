//! # Substitute::Contract::Service::SharedProcessService: `SharedProcessService` declared for the Tauri-backed shim

/// `SharedProcessService` declared for the Tauri-backed shim.
///
/// The upstream class acquires its port through
/// `window.vscode.ipcMessagePort.acquire` (`ipc.mp.js`); the IPCRenderer
/// polyfill patches that acquire for the shared-process response channel and
/// serves the MessagePort itself, so the upstream module works unmodified.
/// Rest ships no `CELSharedProcessService.js`, so `Substitute::Install` does
/// not apply this contract.
pub fn Fn() -> Type::Substitution::TypeSubstitution {
	Type::Substitution::TypeSubstitution {
		Exports: vec![Type::ExportBinding::TypeExportBinding {
			Original: "SharedProcessService".to_string(),

			Replacement: "SharedProcessService".to_string(),
		}],

		Identity: "Rest.SharedProcessService".to_string(),

		IncludeDefault: true,

		OriginalModule: "vs/workbench/services/sharedProcess/electron-browser/\
		                sharedProcessService.js"
			.to_string(),

		ProviderModule: "vs/platform/ipc/electron-browser/\
		                CELSharedProcessService.js"
			.to_string(),

		Service: "sharedProcessService",

		Surface: Type::Surface::TypeSurfaceEnum::Export,
	}
}

use crate::Substitute::Type;
