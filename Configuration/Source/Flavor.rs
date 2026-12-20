//! # Flavor: which build this run is producing
//!
//! ## Contract
//!
//! - `Enum`: the closed set of products Rest can build (`Server`, `Static`,
//!   `ExtensionHost`, `ExtensionHostWorker`, `Desktop`, `IPC`).
//! - `Parse(<Value>) -> Enum`: maps the declared spellings and the aliases
//!   `Web`, `Extension`, `Worker` and `Electron`; empty `<Value>` means
//!   `Server`.
//! - `As_str(&self) -> &'static str`: the declared spelling of the flavour.
//! - `Entries(&self) -> &'static [&'static str]`: the compiled entry modules;
//!   `IPC` carries the static workbench entries plus the node extension host
//!   (no `server.main.js`, since the shell serves the tree over Tauri IPC).
//! - `Serves(&self) -> bool`: true only for `Server`.
//! - Refuses an unknown spelling by printing `refused` and ending the process
//!   with status 1 (mechanism: `match` + `process::exit`).
//!
//! ## Limits
//!
//! - `Desktop` is a legacy Electron workbench kept for measurement, not a
//!   current product.
//! - `Parse` has no `Result`; a bad spelling terminates the run.
//!
//! Because: a closed set carried as a string has no membership rule; a typo
//! would compare unequal forever without failing anything.

/// The product one run builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	/// The node server, which serves the tree itself.
	Server,

	/// The static tree, served by the shell instead.
	Static,

	/// The extension host alone, spawned by a managed Node sidecar.
	ExtensionHost,

	/// The web-worker extension host alone, for browser workbench hosts.
	ExtensionHostWorker,

	/// The Electron desktop workbench (legacy, kept for measurement).
	Desktop,

	/// The IPC transport: the static workbench served over Tauri IPC with the
	/// node extension host.
	IPC,
}

impl Enum {

	/// Read a flavour from its declared spelling.
	///
	/// An unknown spelling prints a refusal and exits the process with status
	/// 1.
	pub fn Parse(Value:&str) -> Self {
		match Value {
			"Static" | "Web" => Enum::Static,

			"ExtensionHost" | "Extension" => Enum::ExtensionHost,

			"ExtensionHostWorker" | "Worker" => Enum::ExtensionHostWorker,

			"Desktop" | "Electron" => Enum::Desktop,

			"IPC" => Enum::IPC,

			"Server" | "" => Enum::Server,

			Other => {
				eprintln!(
					"refused	Product={} (expected Server, Static, \
					 ExtensionHost, ExtensionHostWorker, Desktop or IPC)",
					Other
				);

				std::process::exit(1);
			},
		}
	}

	/// The spelling this flavour is declared with.
	pub fn As_str(&self) -> &'static str {
		match self {
			Enum::Server => "Server",

			Enum::Static => "Static",

			Enum::ExtensionHost => "ExtensionHost",

			Enum::ExtensionHostWorker => "ExtensionHostWorker",

			Enum::Desktop => "Desktop",

			Enum::IPC => "IPC",
		}
	}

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
			Enum::Server => {
				&[
					"vs/workbench/workbench.web.main.js",

					"vs/code/browser/workbench/workbench.js",

					"vs/server/node/server.main.js",

					"vs/workbench/api/node/extensionHostProcess.js",
				]
			},

			// The shell serves the same workbench and starts no node process,
			// so neither `server.main.js` nor the extension host is an entry
			// here.
			Enum::Static => {
				&[
					"vs/workbench/workbench.web.main.js",

					"vs/code/browser/workbench/workbench.js",
				]
			},

			// The extension host alone, for a managed Node sidecar (Cocoon).
			Enum::ExtensionHost => {
				&["vs/workbench/api/node/extensionHostProcess.js"]
			},

			// The web-worker extension host alone, for browser hosts.
			Enum::ExtensionHostWorker => {
				&["vs/workbench/api/worker/extensionHostWorker.js"]
			},

			// The Electron desktop workbench, kept for legacy measurement.
			Enum::Desktop => {
				&[
					"vs/workbench/workbench.desktop.main.js",

					"vs/code/electron-browser/workbench/workbench.js",
				]
			},

			// The IPC product: the static workbench served by the shell over
			// Tauri IPC, with the node extension host spawned by Cocoon. No
			// `server.main.js` - the shell, not a node server, serves the tree.
			Enum::IPC => {
				&[
					"vs/workbench/workbench.web.main.js",

					"vs/code/browser/workbench/workbench.js",

					"vs/workbench/api/node/extensionHostProcess.js",
				]
			},
		}
	}

	/// Whether this flavour serves the tree itself.
	pub fn Serves(&self) -> bool {
		match self {
			Enum::Server => true,

			Enum::Static => false,

			Enum::ExtensionHost => false,

			Enum::ExtensionHostWorker => false,

			Enum::Desktop => false,

			Enum::IPC => false,
		}
	}
}
