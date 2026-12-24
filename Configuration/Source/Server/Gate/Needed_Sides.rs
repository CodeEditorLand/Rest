//! # Server::Gate::Needed_Sides


use crate::Artifact;
use crate::Compiler;
use crate::Configuration;
use crate::Extension;
use crate::Layout;
use crate::Server::Gate::Product::Fn as Product;


/// The module sides a product's tree serves: a `Static`/`IPC` tree serves the
/// web and desktop workbenches and the node extension host (the Sidecar/Cocoon
/// lane: `@vscode/ripgrep-universal`, `node-pty`, `@vscode/spdlog`, ...), an
/// `ExtensionHost` tree only the extension host, a `Server` tree every side.
pub(crate) fn Fn(Product:&str) -> &'static [&'static str] {
	match Product {
		"Static" | "IPC" => &["Node", "Webview", "Desktop", "Shared", "Worker"],

		"ExtensionHost" | "ExtensionHostWorker" => &["Node", "Shared"],

		"Desktop" => &["Webview", "Desktop", "Shared"],

		_ => &["Node", "Webview", "Desktop", "Worker", "Shared"],
	}
}
