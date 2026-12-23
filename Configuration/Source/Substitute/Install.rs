//! # Substitute::Install: place the real providers and replace their modules
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Skip>) -> Report`: writes the three Mountain-backed provider
//!   modules into the compiled tree under `<Root>` and replaces their upstream
//!   modules:
//!   - `vs/platform/telemetry/common/telemetryService.js` becomes a re-export
//!     of `CELTelemetryService.js` (the `Rest.TelemetryService` contract);
//!   - `vs/workbench/services/update/electron-browser/updateService.js` and
//!     `vs/workbench/services/update/browser/updateService.js` become the
//!     `CELUpdateService.js` provider itself (the two update contracts are
//!     registration surfaces, so the provider registers the singleton);
//!   - `vs/platform/extensionManagement/common/extensionGalleryService.js`
//!     becomes a re-export of `CELGalleryService.js`, after the upstream module
//!     is copied beside it as `CELNativeExtensionGalleryService.js` so the
//!     provider can extend it and forward the helper functions.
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
//!   `window.vscode.ipcMessagePort` globals, the electron-browser search
//!   contract by `Rewrite::Search`, and the electron-browser scanner contract
//!   by `Rewrite::Builtin`. The browser search and browser scanner variants are
//!   not rewritten; the desktop product uses the electron-browser modules.
//!
//! Because: the product policy resolves the store's `Substitute` rows when it
//! has them, or the contracts Rest ships a provider for otherwise, and its
//! whole-tree `Apply` pass is restricted to `telemetryService` by default (the
//! update contracts are registration surfaces and the gallery provider is
//! installed beside a copied upstream module). The contracts with a real Rest
//! provider are therefore placed here instead of leaving the compiled
//! workbench on the upstream stubs or no-ops; `Install` remains the owner of
//! the update and gallery provider placement.

use std::path::{Path, PathBuf};

use super::{Contract, Materialize, Type};

/// The marker the telemetry provider and its re-export carry.
pub const TelemetryMarker:&str = "LAND_SUBSTITUTE_TELEMETRY";

/// The marker the gallery provider and its re-export carry.
pub const GalleryMarker:&str = "LAND_SUBSTITUTE_GALLERY";

/// The marker the update provider carries.
pub const UpdateMarker:&str = "LAND_SUBSTITUTE_UPDATE";

/// What one install run wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// Modules whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// Modules that already held the target bytes, or were absent.
	pub Unchanged:usize,

	/// Modules that could not be written, with the reason.
	pub Refused:Vec<String>,
}

/// The compiled telemetry provider.
fn Telemetry_Text() -> &'static str {
	include_str!(concat!(
		env!("OUT_DIR"),
		"/Substitute/Provider/TelemetryService.js"
	))
}

/// The compiled extension-gallery provider.
fn Gallery_Text() -> &'static str {
	include_str!(concat!(
		env!("OUT_DIR"),
		"/Substitute/Provider/ExtensionGalleryService.js"
	))
}

/// The compiled update provider.
fn Update_Text() -> &'static str {
	include_str!(concat!(
		env!("OUT_DIR"),
		"/Substitute/Provider/UpdateService.js"
	))
}

/// One write attempt.
enum Outcome {
	/// The file now holds the target bytes.
	Written,

	/// The file already held the target bytes.
	Unchanged,

	/// The write failed.
	Refused(String),
}

/// Write `Text` to `Path` only when the bytes differ, creating parents.
fn Put(Path:&Path, Text:&str) -> Outcome {
	match std::fs::read_to_string(Path) {
		Ok(Current) => {
			if Current == Text {
				return Outcome::Unchanged;
			}
		},

		Err(Cause) => {
			if Cause.kind() != std::io::ErrorKind::NotFound {
				return Outcome::Refused(format!(
					"{}: {Cause}",
					Path.display()
				));
			}
		},
	}

	if let Some(Parent) = Path.parent() {
		if let Err(Cause) = std::fs::create_dir_all(Parent) {
			return Outcome::Refused(format!("{}: {Cause}", Path.display()));
		}
	}

	match std::fs::write(Path, Text) {
		Ok(_) => Outcome::Written,

		Err(Cause) => Outcome::Refused(format!("{}: {Cause}", Path.display())),
	}
}

/// Record one outcome in the report.
fn Record(Report:&mut Report, Path:&Path, Outcome:Outcome) {
	match Outcome {
		Outcome::Written => Report.Written.push(Path.to_path_buf()),

		Outcome::Unchanged => Report.Unchanged += 1,

		Outcome::Refused(Reason) => Report.Refused.push(Reason),
	}
}

/// Replace an existing module with `Text`, or leave it absent.
fn Replace(Report:&mut Report, Path:&Path, Text:&str) {
	match std::fs::metadata(Path) {
		Ok(_) => {
			Record(Report, Path, Put(Path, Text));
		},

		Err(Cause) => {
			if Cause.kind() == std::io::ErrorKind::NotFound {
				Report.Unchanged += 1;
			} else {
				Report.Refused.push(format!("{}: {Cause}", Path.display()));
			}
		},
	}
}

/// The re-export text for a contract, with its marker comment.
fn ReExport(
	Contract:&Type::Substitution,

	Marker:&str,
) -> Result<String, String> {
	match Materialize::Fn(Contract) {
		Type::Materialization::Ok { Source, .. } => {
			Ok(format!("/*! {Marker} */\n{Source}"))
		},

		Type::Materialization::Refused { Reason } => Err(Reason),
	}
}

/// Install the telemetry provider and re-export it from the upstream module.
fn Telemetry(Root:&Path, Report:&mut Report) {
	let TelemetryContract = Contract::TelemetryService();

	let Original = Root.join(&TelemetryContract.OriginalModule);

	if !Original.is_file() {
		Report.Unchanged += 1;

		return;
	}

	let Provider = Root.join(&TelemetryContract.ProviderModule);

	Record(Report, &Provider, Put(&Provider, Telemetry_Text()));

	match ReExport(&TelemetryContract, TelemetryMarker) {
		Ok(Text) => {
			Replace(Report, &Original, &Text);
		},

		Err(Reason) => {
			Report.Refused.push(format!("telemetry: {Reason}"));
		},
	}
}

/// Install the update provider over both workbench update modules.
fn Update(Root:&Path, Report:&mut Report) {
	let Desktop = Contract::UpdateService();

	let Browser = Contract::AbstractUpdateService();

	let Modules =
		[Desktop.OriginalModule.as_str(), Browser.OriginalModule.as_str()];

	let Present:Vec<&str> = Modules
		.iter()
		.copied()
		.filter(|Each| Root.join(*Each).is_file())
		.collect();

	if Present.is_empty() {
		Report.Unchanged += 1;

		return;
	}

	let Provider = Root.join(&Desktop.ProviderModule);

	Record(Report, &Provider, Put(&Provider, Update_Text()));

	for Module in Present {
		Replace(Report, &Root.join(Module), Update_Text());
	}
}

/// Install the gallery provider, copying the upstream module beside it first.
fn Gallery(Root:&Path, Report:&mut Report) {
	let GalleryContract = Contract::ExtensionGalleryService();

	let Original = Root.join(&GalleryContract.OriginalModule);

	let Provider = Root.join(&GalleryContract.ProviderModule);

	// The provider imports the upstream class as a sibling; the copy must sit
	// beside the provider, not beside the original when those differ.
	let Native = Provider
		.parent()
		.map(|Parent| Parent.join("CELNativeExtensionGalleryService.js"))
		.unwrap_or_else(|| Root.join("CELNativeExtensionGalleryService.js"));

	let Current = match std::fs::read_to_string(&Original) {
		Ok(Text) => Text,

		Err(Cause) => {
			if Cause.kind() == std::io::ErrorKind::NotFound {
				Report.Unchanged += 1;
			} else {
				Report.Refused.push(format!("{}: {Cause}", Original.display()));
			}

			return;
		},
	};

	Record(Report, &Provider, Put(&Provider, Gallery_Text()));

	if Current.contains(GalleryMarker) {
		if !Native.is_file() {
			Report.Refused.push(format!(
				"gallery: {} is already substituted but the native copy {} is \
				 missing",
				Original.display(),
				Native.display()
			));

			return;
		}
	} else {
		Record(Report, &Native, Put(&Native, &Current));
	}

	match ReExport(&GalleryContract, GalleryMarker) {
		Ok(Text) => {
			Record(Report, &Original, Put(&Original, &Text));
		},

		Err(Reason) => {
			Report.Refused.push(format!("gallery: {Reason}"));
		},
	}
}

/// Place the real providers and replace their upstream modules under `Root`.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	let mut Report = Report::default();

	if Skip {
		return Report;
	}

	Telemetry(Root, &mut Report);

	Update(Root, &mut Report);

	Gallery(Root, &mut Report);

	Report
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Write one fixture module.
	fn Write(Root:&Path, Module:&str, Text:&str) {
		let Path = Root.join(Module);

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(&Path, Text).expect("write");
	}

	/// The pass writes every provider, replaces the upstream modules and is
	/// idempotent on a second run.
	#[test]
	fn install_writes_providers_and_replaces_once() {
		let Root = std::env::temp_dir()
			.join(format!("rest-substitute-install-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		Write(
			&Root,
			"vs/platform/telemetry/common/telemetryService.js",
			"export class TelemetryService {}\n",
		);

		Write(
			&Root,
			"vs/platform/extensionManagement/common/\
			 extensionGalleryService.js",
			"export class AbstractExtensionGalleryService {}\n",
		);

		Write(
			&Root,
			"vs/workbench/services/update/electron-browser/updateService.js",
			"// upstream update service\n",
		);

		Write(
			&Root,
			"vs/workbench/services/update/browser/updateService.js",
			"// upstream browser update service\n",
		);

		let First = Fn(&Root, false);

		assert!(First.Refused.is_empty(), "{:?}", First.Refused);

		assert!(!First.Written.is_empty());

		let Telemetry = std::fs::read_to_string(
			Root.join("vs/platform/telemetry/common/CELTelemetryService.js"),
		)
		.expect("telemetry provider");

		assert!(Telemetry.contains(TelemetryMarker));

		assert!(Telemetry.contains("customEndpointTelemetry:publicLog"));

		let TelemetryOriginal = std::fs::read_to_string(
			Root.join("vs/platform/telemetry/common/telemetryService.js"),
		)
		.expect("telemetry re-export");

		assert!(TelemetryOriginal.contains(TelemetryMarker));

		assert!(TelemetryOriginal.contains("CELTelemetryService.js"));

		assert!(TelemetryOriginal.contains("TelemetryService"));

		let Native = std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/\
				 CELNativeExtensionGalleryService.js",
		))
		.expect("native gallery copy");

		assert_eq!(Native, "export class AbstractExtensionGalleryService {}\n");

		let Gallery = std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/CELGalleryService.js",
		))
		.expect("gallery provider");

		assert!(Gallery.contains(GalleryMarker));

		assert!(Gallery.contains("extensions:search"));

		assert!(Gallery.contains("CELNativeExtensionGalleryService.js"));

		let GalleryOriginal = std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/\
				 extensionGalleryService.js",
		))
		.expect("gallery re-export");

		assert!(GalleryOriginal.contains(GalleryMarker));

		assert!(GalleryOriginal.contains("CELGalleryService.js"));

		assert!(
			GalleryOriginal
				.contains("ExtensionGalleryServiceWithNoStorageService")
		);

		let Update = std::fs::read_to_string(Root.join(
			"vs/workbench/services/update/electron-browser/updateService.js",
		))
		.expect("update provider");

		assert!(Update.contains(UpdateMarker));

		assert!(Update.contains("update:checkForUpdates"));

		assert!(Update.contains("IUpdateService"));

		assert!(Update.contains("registerSingleton"));

		let Browser = std::fs::read_to_string(
			Root.join("vs/workbench/services/update/browser/updateService.js"),
		)
		.expect("browser update provider");

		assert_eq!(Browser, Update);

		let Second = Fn(&Root, false);

		assert!(Second.Refused.is_empty(), "{:?}", Second.Refused);

		assert!(
			Second.Written.is_empty(),
			"second run is a no-op: {:?}",
			Second.Written
		);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
