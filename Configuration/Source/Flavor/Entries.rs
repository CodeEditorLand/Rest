//! # Flavor::Entries: the compiled modules a flavour starts from

impl RestFlavor {
	/// The compiled modules this flavour starts from.
	///
	/// Every path here is the `.js` a `.ts` of that name compiles to, and all
	/// sources exist in the pinned dependency: `workbench.web.main.ts`,
	/// `code/browser/workbench/workbench.ts`,
	/// `workbench.desktop.main.ts`,
	/// `code/electron-browser/workbench/workbench.ts`,
	/// `server/node/server.main.ts`,
	/// `api/node/extensionHostProcess.ts` and
	/// `api/worker/extensionHostWorker.ts`.
	pub fn Entries(&self) -> &'static [&'static str] {
		match self {
			// The node server serves the web workbench and runs the extension
			// host; `server.main.js` is its own entry.
			RestFlavor::Server => {
				&[
					"vs/workbench/workbench.web.main.js",
					"vs/code/browser/workbench/workbench.js",
					"vs/server/node/server.main.js",
					"vs/workbench/api/node/extensionHostProcess.js",
				]
			},

			// The shell serves the same workbench and starts no node process,
			// so neither `server.main.js` nor the extension host is an entry
			// here - except for the `Remote` route (`Server::Gate::Serve`),
			// whose `Workbench=RemoteWeb` window loads the local server this
			// tree starts from `serve.js` when `LandRemoteURL` is unset.
			RestFlavor::Static => {
				match crate::Server::Gate::Serve::Fn() {
					true => {
						&[
							"vs/workbench/workbench.web.main.js",
							"vs/code/browser/workbench/workbench.js",
							"vs/server/node/server.main.js",
							"vs/workbench/api/node/extensionHostProcess.js",
						]
					},

					false => {
						&[
							"vs/workbench/workbench.web.main.js",
							"vs/code/browser/workbench/workbench.js",
						]
					},
				}
			},

			// The extension host alone, for a managed Node sidecar (Cocoon).
			// The `Headless` route (`Server::Gate::Serve`) also starts the
			// Node server entry so the extension host agent and WebSocket
			// upgrade are reachable with no workbench window.
			RestFlavor::ExtensionHost => {
				match crate::Server::Gate::Serve::Fn() {
					true => {
						&[
							"vs/server/node/server.main.js",
							"vs/workbench/api/node/extensionHostProcess.js",
						]
					},

					false => &["vs/workbench/api/node/extensionHostProcess.js"],
				}
			},

			// The web-worker extension host alone, for browser hosts.
			RestFlavor::ExtensionHostWorker => {
				&["vs/workbench/api/worker/extensionHostWorker.js"]
			},

			// The static web workbench plus the web-worker extension host: the
			// `Static,ExtensionHostWorker` compile set of the browser/Tauri worker
			// presets. The worker original is served from the same tree so the
			// workbench can spawn it; no node server and no node extension host.
			RestFlavor::WorkerBrowser => {
				&[
					"vs/workbench/workbench.web.main.js",
					"vs/code/browser/workbench/workbench.js",
					"vs/workbench/api/worker/extensionHostWorker.js",
				]
			},

			// The Electron desktop workbench, kept for legacy measurement.
			RestFlavor::Desktop => {
				&[
					"vs/workbench/workbench.desktop.main.js",
					"vs/code/electron-browser/workbench/workbench.js",
				]
			},

			// The IPC product: the static workbench served by the shell over
			// Tauri IPC, with the node extension host spawned by Cocoon. No
			// `server.main.js` - the shell, not a node server, serves the tree.
			RestFlavor::IPC => {
				&[
					"vs/workbench/workbench.web.main.js",
					"vs/code/browser/workbench/workbench.js",
					"vs/workbench/api/node/extensionHostProcess.js",
				]
			},
		}
	}
}

use super::RestFlavor;
