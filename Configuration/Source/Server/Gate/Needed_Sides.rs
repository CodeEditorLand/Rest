//! # Server::Gate::Needed_Sides: the module sides a product's tree serves: `Static`/`IPC` serves web and desktop workbenches and node host, `ExtensionHost` only the host, `Server` every side

/// The module sides a product's tree serves: a `Static`/`IPC` tree serves the
/// web and desktop workbenches and the node extension host (the Sidecar/Cocoon
/// lane: `@vscode/ripgrep-universal`, `node-pty`, `@vscode/spdlog`, ...), an
/// `ExtensionHost` tree only the extension host, a `Server` tree every side.
pub(crate) fn Fn(Product: &str) -> &'static [&'static str] {
	match Product {
		"Static" | "IPC" => &["Node", "Webview", "Desktop", "Shared", "Worker"],

		"ExtensionHost" | "ExtensionHostWorker" => &["Node", "Shared"],

		"Desktop" => &["Webview", "Desktop", "Shared"],

		_ => &["Node", "Webview", "Desktop", "Worker", "Shared"],
	}
}

use crate::{
	Artifact,
	Compiler,
	Configuration,
	Extension,
	Layout,
	Server::Gate::Product::Fn as Product,
};
