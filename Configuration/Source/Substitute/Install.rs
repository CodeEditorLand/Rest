//! # Substitute::Install: place the real providers and replace their modules
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Skip>) -> Report`: writes the Mountain-backed provider
//!   modules into the compiled tree under `<Root>` and replaces their upstream
//!   modules for the service owner `Flavor::ServiceOwner::Of_Process`
//!   classifies for this build; `With_Owner(<Root>, <Skip>, <Owner>)` is the
//!   same pass for one explicit typed owner:
//!   - `vs/platform/telemetry/common/telemetryService.js` becomes a re-export
//!     of `CELTelemetryService.js` (the `Rest.TelemetryService` contract),
//!     after the upstream module is copied beside it as
//!     `CELNativeTelemetryService.js` so the provider can extend it;
//!   - `vs/workbench/services/update/electron-browser/updateService.js` and
//!     `vs/workbench/services/update/browser/updateService.js` become the
//!     `CELUpdateService.js` provider itself on a `LandHost` build only (the
//!     two update contracts are registration surfaces, so the provider
//!     registers the singleton); the Node server, the server-served
//!     `Remote`/`Headless` routes and the Browser/Node shells keep the upstream
//!     `BrowserUpdateService`, and a non-`LandHost` tree that still carries the
//!     Land update marker is refused;
//!   - `vs/platform/extensionManagement/common/extensionGalleryService.js`
//!     becomes a re-export of `CELGalleryService.js`, after the upstream module
//!     is copied beside it as `CELNativeExtensionGalleryService.js` so the
//!     provider can extend it and forward the helper functions; the provider's
//!     decomposed leaves are placed beside it under `ExtensionGalleryService/`.
//! - `MUST` be idempotent: a module whose bytes already equal the text this
//!   pass writes is reported `Unchanged` and not rewritten (mechanism: `Put`).
//! - `MUST` copy the upstream gallery module before replacing it: a module
//!   already carrying `LAND_SUBSTITUTE_GALLERY` is never copied over the native
//!   copy, and a missing native copy beside an already-substituted original is
//!   reported as a refusal rather than silently repaired (mechanism: the marker
//!   check in `Gallery`).
//! - `MUST` skip a provider and its upstream module when the upstream module is
//!   absent (the product may serve only one update variant, or no workbench at
//!   all) without creating either (mechanism: the `is_file` guards and the
//!   `NotFound` branch in `Replace`).
//! - Refuses an I/O failure with the cause in `Report.Refused`; `Skip` returns
//!   an empty report (the master `Disable` gate).
//! - `MUST` take the re-export text from `Substitute::Materialize::Fn` so the
//!   contract remains the one description of the replacement, and take every
//!   original and provider path from the contract rather than repeating it.
//!
//! ## Limits
//!
//! - The provider bodies are compiled TypeScript embedded from
//!   `OUT_DIR/Substitute/Provider/*.js`; this pass places bytes, it does not
//!   parse them.
//! - It does not verify that the provider's exports exist; `Substitute::Infer`
//!   owns that verification.
//! - The other registry contracts (`mainProcessService`,
//!   `sharedProcessService`, `searchService`, `IExtensionsScannerService`) are
//!   not realised here: Rest ships no provider module for them. The
//!   IPC/shared-process contracts are served by `Rewrite/Polyfill/IPCRenderer`
//!   over the upstream `window.vscode.ipcRenderer` and
//!   `window.vscode.ipcMessagePort` globals, both search contracts
//!   (electron-browser and browser registration surfaces) by
//!   `Rewrite::Pass::Search` from one compiled shim on a `LandHost` build only
//!   (`Flavor::ServiceOwner`; the Node server, the server-served routes and the
//!   Browser/Node shells keep the upstream search service), and the scanner
//!   contract by `Rewrite::Pass::Builtin` (the browser
//!   `extensionsScannerService` composes the rewritten browser builtin
//!   scanner).
//!
//! Because: the product policy resolves the store's `Substitute` rows when it
//! has them, or the contracts Rest ships a provider for otherwise, and its
//! whole-tree `Apply` pass is restricted to `telemetryService` by default (the
//! update contracts are registration surfaces and the gallery provider is
//! installed beside a copied upstream module). The contracts with a real Rest
//! provider are therefore placed here instead of leaving the compiled
//! workbench on the upstream stubs or no-ops; `Install` remains the owner of
//! the update and gallery provider placement.

pub mod Contract;

pub mod Write;

pub mod Provider;

#[cfg(test)]
#[path = "Install/Tests/Tests.rs"]
mod Tests;

/// Place the real providers and replace their upstream modules under `Root`.
pub fn Fn(Root: &Path, Skip: bool) -> Report {
	With_Owner(Root, Skip, Active_Service_Owner())
}

/// Place the providers for one explicit service owner.
pub fn With_Owner(Root: &Path, Skip: bool, Owner: ServiceOwner) -> Report {
	let mut Report = Report::default();

	if Skip {
		return Report;
	}

	Telemetry(Root, &mut Report);

	Update(Root, &mut Report, Owner);

	Gallery(Root, &mut Report);

	Report
}

use std::path::{Path, PathBuf};

use crate::{
	Flavor::ServiceOwner::{Of_Process as Active_Service_Owner, ServiceOwner},
	Substitute::{
		Install::{
			Contract::Report::ContractReportRowType as Report,
			Provider::{
				Gallery::Fn as Gallery,
				Telemetry::Fn as Telemetry,
				Update::With_Owner as Update,
			},
		},
		Materialize,
		Type,
	},
};
