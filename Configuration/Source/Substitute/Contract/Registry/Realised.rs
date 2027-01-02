//! # Substitute::Contract::Registry::Realised: the contracts Rest ships a real provider for

/// The contracts Rest ships a real provider for.
///
/// The registry also declares the IPC, shared-process, search and scanner
/// replacements, but Rest places no provider module for those. They are
/// covered by other passes instead: the IPC and shared-process contracts by
/// `Rewrite/Polyfill/IPCRenderer` (the upstream modules read
/// `window.vscode.ipcRenderer` / `window.vscode.ipcMessagePort`, which the
/// polyfill installs and serves), the search contracts (both the
/// electron-browser and browser registration surfaces) by
/// `Rewrite::Pass::Search`, and the scanner contract by
/// `Rewrite::Pass::Builtin` (the browser `extensionsScannerService` composes
/// the rewritten builtin scanner). Only the telemetry, update (two workbench
/// variants) and extension-gallery services below have a Mountain-backed
/// provider compiled into Rest and placed by `Substitute::Install`.
pub fn Fn() -> Vec<Type::Substitution::TypeSubstitution> {
	vec![
		TelemetryService(),
		UpdateService(),
		AbstractUpdateService(),
		ExtensionGalleryService(),
	]
}

use crate::Substitute::{
	Contract::Service::{
		AbstractUpdateService::Fn as AbstractUpdateService,
		ExtensionGalleryService::Fn as ExtensionGalleryService,
		TelemetryService::Fn as TelemetryService,
		UpdateService::Fn as UpdateService,
	},
	Type,
};
