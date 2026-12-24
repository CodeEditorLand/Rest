//! # Substitute::Contract::Registry::Realised

use crate::Substitute::Type;
use crate::Substitute::Contract::Service::TelemetryService::Fn as TelemetryService;
use crate::Substitute::Contract::Service::UpdateService::Fn as UpdateService;
use crate::Substitute::Contract::Service::AbstractUpdateService::Fn as AbstractUpdateService;
use crate::Substitute::Contract::Service::ExtensionGalleryService::Fn as ExtensionGalleryService;


/// The contracts Rest ships a real provider for.
///
/// The registry also declares the IPC, shared-process, search and scanner
/// replacements, but Rest places no provider module for those. They are
/// covered by other passes instead: the IPC and shared-process contracts by
/// `Rewrite/Polyfill/IPCRenderer` (the upstream modules read
/// `window.vscode.ipcRenderer` / `window.vscode.ipcMessagePort`, which the
/// polyfill installs and serves), the electron-browser search contract by
/// `Rewrite::Pass::Search`, and the electron-browser scanner contract by
/// `Rewrite::Pass::Builtin`. The browser search and browser scanner variants are not
/// rewritten (the desktop product uses the electron-browser modules). Only the
/// telemetry, update (two workbench variants) and extension-gallery services
/// below have a Mountain-backed provider compiled into Rest and placed by
/// `Substitute::Install`.
pub fn Fn() -> Vec<Type::Substitution::Struct> {
	vec![
		TelemetryService(),
		UpdateService(),
		AbstractUpdateService(),
		ExtensionGalleryService(),
	]
}
