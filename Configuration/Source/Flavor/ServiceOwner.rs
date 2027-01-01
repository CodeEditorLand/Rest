//! # Flavor::ServiceOwner: which owner serves a product tree's workbench services
//!
//! ## Contract
//!
//! - `ServiceOwner`: the closed set of service owners for the upstream
//!   workbench services Land can replace (`searchService`, `updateService`):
//!   `LandHost` - the Land renderer host installs the `globalThis.__LAND_HOST__`
//!   bridge before the workbench boots and the Mountain-backed provider owns the
//!   service; `StockUpstream` - the stock upstream workbench service stays
//!   registered unchanged (the Node server path, the server-served `Remote` and
//!   `Headless` routes and the Browser/Node shells); `NoWorkbench` - no workbench
//!   module is served (the extension-host-only flavours).
//! - `Of(Flavor, Serve, Shell, Workbench) -> ServiceOwner`: the one pure
//!   classification over the typed flavour, the server-serve gate and the route
//!   dimensions (`Common::Domain::Route::Environment::{Shell, Workbench}`). The
//!   Node server (`Server`), every server-served route and the Browser/Node
//!   shells are `StockUpstream`; the extension-host flavours are `NoWorkbench`;
//!   the Tauri-rendered workbench (`Static`, `IPC`, `WorkerBrowser` and the
//!   legacy `Desktop` compilation with Shell `Tauri`/`Electron`) is `LandHost`.
//!   A missing route manifest falls back to the flavour default (`Desktop`
//!   Electron, `IPC` Bundled, otherwise Tauri Static); a `WorkerBrowser` tree
//!   with Shell `Browser` stays `StockUpstream` (the stock browser workbench
//!   owns its own services).
//! - `Of_Process() -> ServiceOwner`: the same classification from the running
//!   build - the `Product` gate, `Server::Gate::Serve`, the route manifest
//!   (`LandShell`, `LandWorkbench`) and the `TauriDev` live-watch gate (the live
//!   watch builds the Tauri dev tree and carries no `Product` gate).
//! - `MUST` stay the single selection owner for every variant-aware substitute
//!   (`Rewrite::Pass::Search`, `Substitute::Install::Provider::Update`): no pass
//!   probes `Product` or `__LAND_HOST__` on its own.
//!
//! ## Limits
//!
//! - Pure policy plus the process read; it writes nothing and does not prove the
//!   tree carries the host bridge. A missing bridge on a `LandHost` tree stays
//!   the provider's explicit failure, and a stale marker on a non-`LandHost`
//!   tree is refused by the pass that owns the module.
//!
//! Because: the Node server serves the stock workbench and stock extension host,
//! so the Land search and update shims must never replace the upstream services
//! on those routes, while the Tauri-rendered workbench keeps the single
//! Mountain-backed provider.

/// Which owner serves the workbench services a product tree can replace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceOwner {
	/// The Land renderer host installs `__LAND_HOST__` and the Mountain provider
	/// owns the service.
	LandHost,

	/// The stock upstream workbench service stays registered unchanged.
	StockUpstream,

	/// No workbench module is served (extension-host-only tree).
	NoWorkbench,
}

/// Classify one build from its flavour, serve gate and route dimensions.
pub fn Of(
	Flavor:RestFlavor,

	Serve:bool,

	Shell:&str,

	Workbench:&str,
) -> ServiceOwner {
	match Flavor {
		RestFlavor::Server => ServiceOwner::StockUpstream,

		RestFlavor::ExtensionHost | RestFlavor::ExtensionHostWorker => {
			ServiceOwner::NoWorkbench
		},

		RestFlavor::Static
		| RestFlavor::IPC
		| RestFlavor::WorkerBrowser
		| RestFlavor::Desktop => {
			if Serve {
				return ServiceOwner::StockUpstream;
			}

			let Shell = match Shell.trim() {
				"" => {
					match Flavor {
						RestFlavor::Desktop => "Electron",

						_ => "Tauri",
					}
				},

				Value => Value,
			};

			let Workbench = match Workbench.trim() {
				"" => {
					match Flavor {
						RestFlavor::IPC => "Bundled",

						_ => "Static",
					}
				},

				Value => Value,
			};

			match Workbench {
				"None" => ServiceOwner::NoWorkbench,

				"Server" | "RemoteWeb" => ServiceOwner::StockUpstream,

				_ => {
					match Shell {
						"Tauri" | "Electron" => ServiceOwner::LandHost,

						_ => ServiceOwner::StockUpstream,
					}
				},
			}
		},
	}
}

/// Classify the running build from its gates and route manifest.
pub fn Of_Process() -> ServiceOwner {
	let Product =
		Hosted::Environment::Read::String("Product").unwrap_or_default();

	if Product.trim().is_empty() && crate::Flag!("TauriDev") {
		return ServiceOwner::LandHost;
	}

	let Flavor = RestFlavor::Parse(&Product);

	if Flavor == RestFlavor::Server {
		return ServiceOwner::StockUpstream;
	}

	if matches!(
		Flavor,
		RestFlavor::ExtensionHost | RestFlavor::ExtensionHostWorker
	) {
		return ServiceOwner::NoWorkbench;
	}

	let Serve = crate::Server::Gate::Serve::Fn();

	let Shell = Hosted::Environment::Read::String(
		Common::Domain::Route::Environment::Shell,
	)
	.unwrap_or_default();

	let Workbench = Hosted::Environment::Read::String(
		Common::Domain::Route::Environment::Workbench,
	)
	.unwrap_or_default();

	Of(Flavor, Serve, &Shell, &Workbench)
}

#[cfg(test)]
mod Tests {
	#[test]
	fn Of_Keeps_Server_Variants_On_Stock_Upstream_Services() {
		for (Flavor, Serve, Shell, Workbench) in [
			(super::RestFlavor::Server, true, "", ""),
			(super::RestFlavor::Server, false, "Tauri", "Server"),
			(super::RestFlavor::Static, true, "Tauri", "RemoteWeb"),
			(super::RestFlavor::Static, false, "Browser", "Bundled"),
			(super::RestFlavor::Static, false, "Node", "Server"),
			(super::RestFlavor::Static, false, "Node", "None"),
			(super::RestFlavor::WorkerBrowser, false, "Browser", "Bundled"),
		] {
			assert_ne!(
				super::Of(Flavor, Serve, Shell, Workbench),
				super::ServiceOwner::LandHost,
				"{Flavor:?} Serve={Serve} Shell={Shell} Workbench={Workbench}"
			);
		}

		assert_eq!(
			super::Of(super::RestFlavor::Server, false, "Tauri", "Server"),
			super::ServiceOwner::StockUpstream
		);

		assert_eq!(
			super::Of(super::RestFlavor::Static, true, "Tauri", "RemoteWeb"),
			super::ServiceOwner::StockUpstream
		);
	}

	#[test]
	fn Of_Selects_The_Land_Host_For_Tauri_Static_Workbenches() {
		for (Flavor, Shell, Workbench) in [
			(super::RestFlavor::Static, "Tauri", "Static"),
			(super::RestFlavor::Static, "Tauri", "Bundled"),
			(super::RestFlavor::Static, "Tauri", "Embedded"),
			(super::RestFlavor::WorkerBrowser, "Tauri", "Static"),
			(super::RestFlavor::WorkerBrowser, "Tauri", "Bundled"),
			(super::RestFlavor::IPC, "Tauri", "Bundled"),
			(super::RestFlavor::Desktop, "Electron", "Desktop"),
		] {
			assert_eq!(
				super::Of(Flavor, false, Shell, Workbench),
				super::ServiceOwner::LandHost,
				"{Flavor:?} Shell={Shell} Workbench={Workbench}"
			);
		}
	}

	#[test]
	fn Of_Reports_No_Workbench_For_Extension_Host_Flavours() {
		for (Flavor, Serve, Shell, Workbench) in [
			(super::RestFlavor::ExtensionHost, false, "", ""),
			(super::RestFlavor::ExtensionHost, true, "Node", "None"),
			(super::RestFlavor::ExtensionHostWorker, false, "", ""),
			(super::RestFlavor::Static, false, "Tauri", "None"),
		] {
			assert_eq!(
				super::Of(Flavor, Serve, Shell, Workbench),
				super::ServiceOwner::NoWorkbench,
				"{Flavor:?} Serve={Serve} Shell={Shell} Workbench={Workbench}"
			);
		}
	}
}

use super::RestFlavor;
