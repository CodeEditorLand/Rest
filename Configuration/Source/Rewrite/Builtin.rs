//! # Rewrite::Builtin: builtin extensions scanned from the shipped manifest
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the two owned modules under
//!   `Root`:
//!   - `vs/workbench/services/extensionManagement/browser/
//!     builtinExtensionsScannerService.js` so `scanBuiltinExtensions()` loads
//!     the 80 builtin extension rows from the shipped
//!     `extensions.manifest.json` (fetched at
//!     `FileAccess.asBrowserUri("vs/../../extensions.manifest.json")` or read
//!     from `globalThis.__LAND_BUILTIN_EXTENSIONS__`) when the constructor
//!     found none (the built workbench path, where `environmentService.isBuilt`
//!     yields `bundledExtensions = []`);
//!   - `vs/workbench/services/extensions/electron-browser/
//!     extensionsScannerService.js` so the Electron-type workbench (the
//!     `debug-mountain` bundle) falls back to the same manifest rows when its
//!     `IFileService` scan of `URI.file(builtinExtensionsPath)` yields nothing
//!     (the embedded web context has no `file://` file system).
//! - `MUST` be marker-guarded (`/* LAND_BUILTIN_EXTENSIONS_MANIFEST */` for the
//!   browser scanner, `/* LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON */` for the
//!   electron scanner) and idempotent: a module that already carries its
//!   marker, or does not carry the exact original text, is reported
//!   `Unchanged`. The electron wrapper is appended after the module body (after
//!   `let ExtensionsScannerService = class`), because it touches
//!   `ExtensionsScannerService.prototype` and a top-level `let` is in its
//!   temporal dead zone before the class declaration runs; a marker found
//!   before the class declaration is repaired by stripping and re-appending.
//! - `MUST` map each manifest row `{id, manifest, path}` to the same
//!   `IScannedBuiltinExtension` shape the dev path builds (`identifier: {id}`,
//!   `location = joinPath(parent of builtinExtensionsPath, row.path)` since
//!   `row.path` already includes the `extensions/` segment, `type:
//!   ExtensionType.System`, `isBuiltin: true`, `manifest: row.manifest`,
//!   `targetPlatform: TargetPlatform.WEB`, `validations: []`, `isValid: true`,
//!   `preRelease: false`).
//! - `MUST` swallow a fetch/parse error through `this.logService.error` so the
//!   scanner still resolves with the promises it has.
//! - Refuses a missing module or a skip by returning `Report::default()`
//!   (mechanism: `let Ok(Text) = ... else`).
//!
//! ## Limits
//!
//! - Owns two modules; other extension-scan paths (user extensions, gallery)
//!   are untouched.
//! - The manifest must be reachable at the workbench origin
//!   (`extensions.manifest.json`, placed by
//!   `Maintain::Build::Mountain::Tauri`).

use std::path::{Path, PathBuf};

/// What the builtin-scanner pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// The module whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// The module that already carried the marker (or lacked the original).
	pub Unchanged:usize,
}

/// The marker the rewritten method carries.
const Marker:&str = "/* LAND_BUILTIN_EXTENSIONS_MANIFEST */";

/// The marker the electron scanner patch carries.
const ElectronMarker:&str = "/* LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON */";

/// The import anchor in the electron scanner module.
const ElectronImportAnchor:&str =
	"import { URI } from \"../../../../base/common/uri.js\";\n";

/// The export anchor in the electron scanner module.
const ElectronExportAnchor:&str = "export { ExtensionsScannerService };\n";

/// The electron scanner patch imports (inserted at the URI import anchor).
const ElectronImports:&str = r#"import { builtinExtensionsPath, FileAccess } from "../../../../base/common/network.js";
import { ExtensionType, TargetPlatform } from "../../../../platform/extensions/common/extensions.js";
"#;

/// The electron scanner patch body: a manifest fallback for
/// `scanSystemExtensions` when the file-system scan yields nothing. Appended
/// after the module body: the wrapper touches
/// `ExtensionsScannerService.prototype` and a top-level `let` binding is in
/// the temporal dead zone until its declaration runs, so prepending this
/// before the class definition throws at module evaluation and the scanner
/// singleton never registers.
///
/// The fallback rows carry a `file:` location built from the on-disk builtin
/// extensions root Mountain reports in `configuration.builtinExtensionsPath`
/// (read through `environmentService.configuration`; `environmentService`
/// `builtinExtensionsPath` is a virtual `/Static/extensions` path in the
/// webview). VS Code's
/// `ExtensionManagementServerService.getExtensionManagementServer` accepts
/// only `file:`/`vscodeRemote:` schemes and throws `Invalid Extension` for an
/// `http:` location, which aborts `_resolveAndProcessExtensions` before any
/// language/grammar extension point is handled.
const ElectronWrapper:&str = r#"/* LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON */
const __LandScanSystemExtensions = ExtensionsScannerService.prototype.scanSystemExtensions;
ExtensionsScannerService.prototype.scanSystemExtensions = async function(scanOptions) {
	let scanned = [];
	try {
		scanned = await __LandScanSystemExtensions.call(this, scanOptions);
	} catch (error) {
		this.logService.error(error);
	}
	if (scanned && scanned.length) {
		return scanned;
	}
	try {
		const data = globalThis.__LAND_BUILTIN_EXTENSIONS__ ?? await (await fetch(FileAccess.asBrowserUri("vs/../../extensions.manifest.json").toString(true))).json();
		const rows = data && data.extensions ? data.extensions : [];
		const Config = this.environmentService && this.environmentService.configuration;
		const ExtensionsPath = Config && typeof Config.builtinExtensionsPath === "string" ? Config.builtinExtensionsPath : "";
		const diskRoot = ExtensionsPath && ExtensionsPath.charAt(0) === "/" && ExtensionsPath.indexOf("/Static/") !== 0 ? URI.joinPath(URI.file(ExtensionsPath), "..") : URI.joinPath(this.systemExtensionsLocation || FileAccess.asBrowserUri(builtinExtensionsPath), "..");
		return rows.map((row) => ({
			identifier: { id: row.id },
			location: URI.joinPath(diskRoot, row.path),
			type: ExtensionType.System,
			isBuiltin: true,
			manifest: row.manifest,
			targetPlatform: TargetPlatform.WEB,
			validations: [],
			isValid: true,
			preRelease: false
		}));
	} catch (error) {
		this.logService.error(error);
		return scanned || [];
	}
};
"#;

/// The compiled method text the rewrite replaces.
const Original:&str = "\tasync scanBuiltinExtensions() {\n\t\treturn [...await Promise.all(this.builtinExtensionsPromises)];\n\t}";

/// The replacement method text.
const Replacement:&str = r#"	async scanBuiltinExtensions() {
		/* LAND_BUILTIN_EXTENSIONS_MANIFEST */
		if (this.builtinExtensionsPromises.length === 0) {
			try {
				const data = globalThis.__LAND_BUILTIN_EXTENSIONS__ ?? await (await fetch(FileAccess.asBrowserUri("vs/../../extensions.manifest.json").toString(true))).json();
				const rows = data && data.extensions ? data.extensions : [];
				const appRoot = URI.joinPath(FileAccess.asBrowserUri(builtinExtensionsPath), "..");
				this.builtinExtensionsPromises = rows.map(async (row) => ({
					identifier: { id: row.id },
					location: URI.joinPath(appRoot, row.path),
					type: ExtensionType.System,
					isBuiltin: true,
					manifest: row.manifest,
					targetPlatform: TargetPlatform.WEB,
					validations: [],
					isValid: true,
					preRelease: false
				}));
			} catch (error) {
				this.logService.error(error);
			}
		}
		return [...await Promise.all(this.builtinExtensionsPromises)];
	}"#;

/// Rewrite the builtin extensions scanners under `Root` to read the manifest.
pub fn Files(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let mut Report = Report::default();

	let Path = Root.join(
		"vs/workbench/services/extensionManagement/browser/builtinExtensionsScannerService.js",
	);

	if let Ok(Text) = std::fs::read_to_string(&Path) {
		if Text.contains(Marker) || !Text.contains(Original) {
			Report.Unchanged += 1;
		} else {
			let Next = Text.replacen(Original, Replacement, 1);

			if std::fs::write(&Path, Next).is_ok() {
				Report.Written.push(Path);
			}
		}
	}

	let Electron = Root.join(
		"vs/workbench/services/extensions/electron-browser/extensionsScannerService.js",
	);

	if let Ok(Text) = std::fs::read_to_string(&Electron) {
		let MarkerAt = Text.find(ElectronMarker);

		let ClassAt = Text.find("let ExtensionsScannerService = class");

		// The wrapper must run after the class binding is initialised; a
		// marker before the class declaration is a previously prepended
		// (TDZ-broken) patch that gets repaired below.
		let Placed = match (MarkerAt, ClassAt) {
			(Some(At), Some(Class)) => At > Class,

			_ => false,
		};

		if Placed {
			// The wrapper is the module tail: rewrite it when it changed so a
			// live tree picks up the current patch without a tree rebuild.
			let At = MarkerAt.unwrap_or(Text.len());

			let Head = Text[..At].trim_end();

			let Next = format!("{}\n{}", Head, ElectronWrapper);

			if Next == Text {
				Report.Unchanged += 1;
			} else if std::fs::write(&Electron, Next).is_ok() {
				Report.Written.push(Electron);
			} else {
				Report.Unchanged += 1;
			}
		} else if let (Some(Import), Some(_Export)) =
			(Text.find(ElectronImportAnchor), Text.find(ElectronExportAnchor))
		{
			let Base = match MarkerAt {
				Some(At) => {
					let Tail = &Text[At..];

					let End = Tail
						.find("};\n")
						.map(|Offset| At + Offset + 3)
						.unwrap_or(Text.len());

					let Without = format!("{}{}", &Text[..At], &Text[End..]);

					Without.replacen(ElectronImports, "", 1)
				},

				None => Text,
			};

			let ImportEnd = Base
				.find(ElectronImportAnchor)
				.map(|At| At + ElectronImportAnchor.len())
				.unwrap_or(Import);

			let Mutated = format!(
				"{}{}{}",
				&Base[..ImportEnd],
				ElectronImports,
				&Base[ImportEnd..]
			);

			let Next = format!("{}\n{}", Mutated.trim_end(), ElectronWrapper);

			if std::fs::write(&Electron, Next).is_ok() {
				Report.Written.push(Electron);
			}
		} else {
			Report.Unchanged += 1;
		}
	}

	Report
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The pass rewrites once, then reports the module unchanged.
	#[test]
	fn builtin_scanner_rewritten_once() {
		let Dir = std::env::temp_dir()
			.join(format!("rest-builtin-rewrite-{}", std::process::id()));

		let Path = Dir.join(
			"vs/workbench/services/extensionManagement/browser/builtinExtensionsScannerService.js",
		);

		let _ = std::fs::remove_dir_all(&Dir);

		std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

		std::fs::write(&Path, format!("class X {{\n{Original}\n}}\n")).unwrap();

		let First = Files(&Dir, false);

		assert_eq!(First.Written.len(), 1, "first run rewrites the module");

		assert_eq!(First.Unchanged, 0);

		let Text = std::fs::read_to_string(&Path).unwrap();

		assert!(
			Text.contains(Marker),
			"the rewritten method carries the marker"
		);

		assert!(
			Text.contains("extensions.manifest.json"),
			"the rewritten method fetches the manifest"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second run is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}

	/// The electron scanner gets the manifest fallback once, before its export.
	#[test]
	fn electron_scanner_rewritten_once() {
		let Dir = std::env::temp_dir().join(format!(
			"rest-builtin-rewrite-electron-{}",
			std::process::id()
		));

		let Path = Dir.join(
			"vs/workbench/services/extensions/electron-browser/extensionsScannerService.js",
		);

		let _ = std::fs::remove_dir_all(&Dir);

		std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

		std::fs::write(
			&Path,

			format!(
				"{ElectronImportAnchor}class X {{}}\n{ElectronExportAnchor}registerSingleton();\n"
			),
		)
		.unwrap();

		let First = Files(&Dir, false);

		assert_eq!(
			First.Written.len(),
			1,
			"first run rewrites the electron scanner"
		);

		let Text = std::fs::read_to_string(&Path).unwrap();

		assert!(Text.contains(ElectronMarker));

		assert!(Text.contains("scanSystemExtensions"));

		assert!(
			Text.find(ElectronMarker).unwrap()
				< Text.find(ElectronExportAnchor).unwrap(),
			"the patch lands before the export"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second run is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}
}
