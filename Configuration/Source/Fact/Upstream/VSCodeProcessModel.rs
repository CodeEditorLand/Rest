//! # Fact::Upstream::VSCodeProcessModel: publish upstream VS Code + Land runtime process-model facts
//!
//! ## Contract
//! - `Publish(Store_Path, Root) -> Result<usize, String>` derives typed
//!   `Store::Upstream::VSCodeProcessModel` rows from the pinned upstream VS Code
//!   process architecture entry sources (main, renderer/workbench, extension host,
//!   shared process, utility/PTY host, webviews, external) and Land runtime owner
//!   roots (Mountain/Tauri host, Cocoon extension host, Wind preload, Sky bridge,
//!   Air/Vine/Grove daemons, external LSP/DAP/git) by scanning repository layout
//!   presence, then writes the rows through `Store::Upstream::VSCodeProcessModel::Write`.
//! - `MUST` derive from upstream/runtime source presence, never a hand process table.
//! ## Limits
//! - Layout-presence extraction only; wiring into the `Rest Inspect Fact` pipeline
//!   and converting remaining internal process descriptor call sites are follow-ups.

use std::path::Path;

/// One candidate process architecture entry: (role, process, kind, owner, host, relative source path).
fn Candidates() -> Vec<(&'static str, &'static str, &'static str, &'static str, &'static str, &'static str)> {
	vec![
		("main", "MountainHost", "Main", "Rust", "Tauri", "Element/Mountain/Configuration/Source/Binary/Main/Entry/Run.rs"),
		("renderer", "TauriWebView", "Renderer", "StockTS", "TauriWebView", "Element/Wind/Source/Function/Sky/Bridge/Function/CreateTauriBridge.ts"),
		("extension-host", "CocoonExtensionHost", "ExtensionHost", "Node", "Cocoon", "Element/Cocoon/Source/Main.ts"),
		("renderer", "WindPreload", "Renderer", "StockTS", "Wind", "Element/Wind/Source/Preload.ts"),
		("renderer", "SkyBridge", "Renderer", "StockTS", "Sky", "Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts"),
		("daemon", "AirDaemon", "Daemon", "Rust", "Air", "Element/Air/Source/Main.rs"),
		("daemon", "VineDaemon", "Daemon", "Rust", "Vine", "Element/Vine/Source/Main.rs"),
		("daemon", "GroveDaemon", "Daemon", "Rust", "Grove", "Element/Grove/Source/Main.rs"),
		("shared", "SharedProcess", "Shared", "Rust", "Hosted", "Substrate/Hosted/Source/Process.rs"),
		("utility", "PtyHost", "Utility", "Rust", "Mountain", "Element/Mountain/Configuration/Source/Terminal/Process.rs"),
		("webview", "WebviewHost", "Webview", "StockTS", "Sky", "Element/Sky/Source/Function/Sky/Bridge/InstallWebView.ts"),
		("external", "LanguageServer", "External", "External", "LSP", "Substrate/Hosted/Source/Process/Specification.rs"),
		("external", "DebugAdapter", "External", "External", "DAP", "Substrate/Hosted/Source/Process/Specification.rs"),
		("external", "GitCLI", "External", "External", "Git", "Substrate/Hosted/Source/Process/Specification.rs"),
		("upstream-main", "VSCodeMain", "Main", "StockTS", "Upstream", "Dependency/Microsoft/Dependency/Editor/src/vs/editor/editor.main.ts"),
		("upstream-renderer", "VSCodeWorkbench", "Renderer", "StockTS", "Upstream", "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/workbench.desktop.main.ts"),
		("upstream-extension-host", "VSCodeExtensionHost", "ExtensionHost", "Node", "Upstream", "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/node/extensionHostProcess.ts"),
		("upstream-shared", "VSCodeSharedProcess", "Shared", "StockTS", "Upstream", "Dependency/Microsoft/Dependency/Editor/src/vs/platform/sharedProcess/node/sharedProcessMain.ts"),
		("upstream-utility", "VSCodePtyHost", "Utility", "StockTS", "Upstream", "Dependency/Microsoft/Dependency/Editor/src/vs/platform/terminal/node/ptyHostMain.ts"),
	]
}

/// Derives and publishes VSCodeProcessModel rows from upstream/runtime source presence.
pub fn Publish(Store_Path:&Path, Root:&Path) -> Result<usize, String> {
	let mut Rows:Vec<Store::Upstream::VSCodeProcessModel::Type> = Vec::new();
	let mut Index = 0u32;
	for (Role, Process, Kind, Owner, Host, Relative) in Candidates() {
		if !Root.join(Relative).exists() { continue; }
		Rows.push(Store::Upstream::VSCodeProcessModel::Type { Index, Role:Role.to_string(), Process:Process.to_string(), Kind:Kind.to_string(), Owner:Owner.to_string(), Host:Host.to_string(), Entry:Relative.to_string(), Source:format!("upstream-or-runtime-layout:{Relative}") });
		Index += 1;
	}
	Store::Upstream::VSCodeProcessModel::Write(Store_Path, &Rows)?;
	Ok(Rows.len())
}
