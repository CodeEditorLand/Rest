//! # Flavor: which build this run is producing
//!
//! ## Contract
//!
//! - `Enum`: the closed set of products Rest can build (`Server`, `Static`,
//!   `ExtensionHost`, `ExtensionHostWorker`, `WorkerBrowser`, `Desktop`,
//!   `IPC`).
//! - `Parse(<Value>) -> Enum`: maps the declared spellings and the aliases
//!   `Web`, `Extension`, `Worker` and `Electron`; empty `<Value>` means
//!   `Server`.
//! - `As_str(&self) -> &'static str`: the declared spelling of the flavour.
//! - `Entries(&self) -> &'static [&'static str]`: the compiled entry modules;
//!   `IPC` carries the static workbench entries plus the node extension host
//!   (no `server.main.js`, since the shell serves the tree over Tauri IPC);
//!   `WorkerBrowser` carries the static workbench entries plus the upstream
//!   browser worker extension-host entry
//!   `vs/workbench/api/worker/extensionHostWorker.js` (no `server.main.js`
//!   and no node extension host), for presets whose compile set is
//!   `Static,ExtensionHostWorker`.
//! - `Serves(&self) -> bool`: true only for `Server`.
//! - `ServiceOwner`: the closed set of workbench-service owners and the one
//!   variant classification (`Of`, `Of_Process`) the Search and Update
//!   substitutes select their owner from: the Tauri-rendered workbench is the
//!   `LandHost`, the Node server and the server-served routes stay
//!   `StockUpstream`, and the extension-host-only flavours are `NoWorkbench`.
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

/// Read a flavour from its declared spelling.
pub mod Parse;

/// The spelling this flavour is declared with.
pub mod As_str;

/// The compiled modules this flavour starts from.
pub mod Entries;

/// Whether this flavour serves the tree itself.
pub mod Serves;

/// Which owner serves a product tree's workbench services.
pub mod ServiceOwner;

/// The product one run builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestFlavor {
	/// The node server, which serves the tree itself.
	Server,

	/// The static tree, served by the shell instead.
	Static,

	/// The extension host alone, spawned by a managed Node sidecar.
	ExtensionHost,

	/// The web-worker extension host alone, for browser workbench hosts.
	ExtensionHostWorker,

	/// The static web workbench plus the upstream web-worker extension host, for
	/// browser/Tauri worker presets whose compile set is
	/// `Static,ExtensionHostWorker`.
	WorkerBrowser,

	/// The Electron desktop workbench (legacy, kept for measurement).
	Desktop,

	/// The IPC transport: the static workbench served over Tauri IPC with the
	/// node extension host.
	IPC,
}
