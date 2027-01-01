//! # Server::Gate::Serve: whether the tree is served by the Node server
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true when the `Product` gate serves the tree itself
//!   (`Server`) or when the route preset names a profile whose runtime starts
//!   the Rest Node server from this tree even though the Rest compile product
//!   is narrower:
//!   - `Remote` / `R12` / `R20` (`Workbench=RemoteWeb`,
//!     `ExtensionHost=ServerNode`, `Transport=ServerWS`, `Product=Static`):
//!     Mountain's `RemoteWeb` window loads the local server launched from
//!     `serve.js` when `LandRemoteURL` is unset (`Remote_Smoke_R12_R20`
//!     requires `serve.js`).
//!   - `Headless` / `R33` (`Workbench=None`, `ExtensionHost=CocoonNode`,
//!     `Transport=WebSocketDirect`, `Product=ExtensionHost`): the server hosts
//!     the extension host and WebSocket upgrade with no workbench window.
//!
//! ## Limits
//!
//! - Reads `LandPreset`, then `LandBundleRoute`, then `LandRoute` from the
//!   process environment; an absent or unknown route leaves only the `Product`
//!   gate's answer.

/// Whether this tree is served by the Node server entry (`serve.js`).
pub fn Fn() -> bool {
	if crate::Server::Gate::Product::Fn().Serves() {
		return true;
	}

	for Key in [
		"LandPreset",
		"LandBundleRoute",
		Common::Domain::Route::Environment::Route,
	] {
		let Value = Hosted::Environment::Read::String(Key).unwrap_or_default();

		match Value.trim() {
			"Remote" | "Headless" | "R12" | "R20" | "R33" => return true,

			_ => {},
		}
	}

	false
}

use crate::{Artifact, Compiler, Configuration, Extension, Layout};
