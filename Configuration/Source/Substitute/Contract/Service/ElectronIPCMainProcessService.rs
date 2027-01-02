//! # Substitute::Contract::Service::ElectronIPCMainProcessService: `ElectronIPCMainProcessService` declared for the Tauri-backed provider

/// `ElectronIPCMainProcessService` declared for the Tauri-backed provider.
///
/// The upstream class constructs an `IPCElectronClient`, which imports
/// `ipcRenderer` from `vs/base/parts/sandbox/electron-browser/globals.js`
/// (`window.vscode.ipcRenderer`). `Rewrite/Polyfill/IPCRenderer` installs that
/// global and serves the `vscode:hello`/`vscode:message` binary-IPC loopback,
/// so the upstream module works unmodified and needs no provider. Rest does
/// not ship `TauriMainProcessService.js`, so `Substitute::Install` does not
/// apply this contract.
pub fn Fn() -> Type::Substitution::TypeSubstitution {
	Type::Substitution::TypeSubstitution {
		Exports: vec![Type::ExportBinding::TypeExportBinding {
			Original: "ElectronIPCMainProcessService".to_string(),

			Replacement: "TauriMainProcessService".to_string(),
		}],

		Identity: "Rest.ElectronIPCMainProcessService".to_string(),

		IncludeDefault: false,

		OriginalModule:
			"vs/platform/ipc/electron-browser/mainProcessService.js".to_string(),

		ProviderModule: "vs/platform/ipc/electron-browser/\
		                TauriMainProcessService.js"
			.to_string(),

		Service: "mainProcessService",

		Surface: Type::Surface::TypeSurfaceEnum::Export,
	}
}

use crate::Substitute::Type;
