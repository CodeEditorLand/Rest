//! # Rewrite::Builtin: builtin extensions scanned from the shipped manifest
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the two owned modules under
//!   `Root`:
//!   - `vs/workbench/services/extensionManagement/browser/
//!     builtinExtensionsScannerService.js` so its `async
//!     scanBuiltinExtensions()` method is replaced with the method from the
//!     compiled `Builtin/Scanner.ts` program (marker `/*!
//!     LAND_BUILTIN_EXTENSIONS_MANIFEST */`), which loads the 80 builtin
//!     extension rows from the shipped `extensions.manifest.json` (fetched at
//!     `FileAccess.asBrowserUri("vs/../../extensions.manifest.json")` or read
//!     from `globalThis.__LAND_BUILTIN_EXTENSIONS__`) when the constructor
//!     found none (the built workbench path, where `environmentService.isBuilt`
//!     yields `bundledExtensions = []`);
//!   - `vs/workbench/services/extensions/electron-browser/
//!     extensionsScannerService.js` so the Electron-type workbench (the
//!     `debug-mountain` bundle) falls back to the same manifest rows when its
//!     `IFileService` scan of `URI.file(builtinExtensionsPath)` yields nothing
//!     (the embedded web context has no `file://` file system). The compiled
//!     `Builtin/Electron.ts` program supplies both the two imports (inserted
//!     after the module's `URI` import anchor) and the wrapper appended after
//!     the module body.
//! - `MUST` be marker-guarded (`/*! LAND_BUILTIN_EXTENSIONS_MANIFEST */` for
//!   the browser scanner, `/*! LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON */`
//!   for the electron scanner) and idempotent: a module that already carries
//!   its marker, or does not carry the `async scanBuiltinExtensions()` method
//!   (mechanism: brace-matched span replace), is reported `Unchanged`. The
//!   electron wrapper is appended after the module body (after `let
//!   ExtensionsScannerService = class`), because it touches
//!   `ExtensionsScannerService.prototype` and a top-level `let` is in its
//!   temporal dead zone before the class declaration runs; a marker found
//!   before the class declaration is repaired by stripping and re-appending.
//!   The plain-comment electron marker an earlier build wrote is still located,
//!   so a live tree carrying the old wrapper is repaired, not doubled.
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
//!   (mechanism: `if let Ok(Text) = ...`).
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

/// The marker the rewritten browser scanner method carries.
const Marker:&str = "/*! LAND_BUILTIN_EXTENSIONS_MANIFEST */";

/// The marker the electron scanner patch carries.
const ElectronMarker:&str = "/*! LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON */";

/// The plain-comment electron marker an earlier build wrote; still located so
/// a live tree carrying the old wrapper is repaired, not doubled.
const ElectronMarker_Legacy:&str =
	"/* LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON */";

/// The signature of the method the browser scanner rewrite replaces.
const Signature:&str = "async scanBuiltinExtensions()";

/// The import anchor in the electron scanner module.
const ElectronImportAnchor:&str =
	"import { URI } from \"../../../../base/common/uri.js\";\n";

/// The export anchor in the electron scanner module.
const ElectronExportAnchor:&str = "export { ExtensionsScannerService };\n";

/// The compiled `Builtin/Electron.ts` program: the imports and wrapper. Reads
/// the live payload directory when a watch session set `RestPayloadDir`, else
/// the compile-time embedded copy.
fn Electron_Program() -> String {
	crate::Rewrite::Live_Compiled(
		"Builtin",
		"Electron",
		crate::Rewrite::Compiled!("Builtin", "Electron"),
	)
}

/// The compiled `Builtin/Scanner.ts` program: a class wrapper around the
/// method so esbuild parses it; only the method text is spliced. Live when the
/// watch compiled it.
fn Scanner_Program() -> String {
	crate::Rewrite::Live_Compiled(
		"Builtin",
		"Scanner",
		crate::Rewrite::Compiled!("Builtin", "Scanner"),
	)
}

/// The method text from the compiled `Builtin/Scanner` program.
fn Replacement() -> Option<String> {
	let Program = Scanner_Program();

	let Start = Program.find(Signature)?;

	let End = Block_End(&Program, Start)?;

	Some(Program[Start..End].to_string())
}

/// The imports and wrapper of the compiled `Builtin/Electron` program, split
/// at its marker: the import lines inserted after the `URI` import anchor and
/// the wrapper appended at the module tail.
fn Electron_Parts() -> (String, String) {
	let Program = Electron_Program();

	match Program.find(ElectronMarker) {
		Some(At) => (Program[..At].to_string(), Program[At..].to_string()),

		None => (String::new(), Program),
	}
}

/// The exclusive end of the first braced block at or after `Start`.
fn Block_End(Text:&str, Start:usize) -> Option<usize> {
	let Open = Start + Text[Start..].find('{')?;

	let mut Depth = 0usize;

	let mut End = None;

	for (Offset, Char) in Text[Open..].char_indices() {
		match Char {
			'{' => Depth += 1,

			'}' => {
				Depth = Depth.saturating_sub(1);

				if Depth == 0 {
					End = Some(Open + Offset + 1);

					break;
				}
			},

			_ => {},
		}
	}

	End
}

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
		if let (Some(Start), Some(Body)) =
			(Text.find(Signature), Replacement())
		{
			match Block_End(&Text, Start) {
				Some(End) => {
					let Next =
						format!("{}{}{}", &Text[..Start], Body, &Text[End..]);

					if Next == Text {
						Report.Unchanged += 1;
					} else if std::fs::write(&Path, Next).is_ok() {
						Report.Written.push(Path);
					} else {
						Report.Unchanged += 1;
					}
				},

				None => {
					Report.Unchanged += 1;
				},
			}
		} else {
			Report.Unchanged += 1;
		}
	}

	let Electron = Root.join(
		"vs/workbench/services/extensions/electron-browser/extensionsScannerService.js",
	);

	if let Ok(Text) = std::fs::read_to_string(&Electron) {
		let (ElectronImports, ElectronWrapper) = Electron_Parts();

		let MarkerAt = Text
			.find(ElectronMarker)
			.or_else(|| Text.find(ElectronMarker_Legacy));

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

					Without.replacen(ElectronImports.as_str(), "", 1)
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

		std::fs::write(
			&Path,

			"class X {\n\tasync scanBuiltinExtensions() {\n\t\treturn [...await Promise.all(this.builtinExtensionsPromises)];\n\t}\n}\n",
		)
		.unwrap();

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

	/// A module without the method is left unchanged.
	#[test]
	fn builtin_scanner_without_method_is_unchanged() {
		let Dir = std::env::temp_dir().join(format!(
			"rest-builtin-rewrite-absent-{}",
			std::process::id()
		));

		let Path = Dir.join(
			"vs/workbench/services/extensionManagement/browser/builtinExtensionsScannerService.js",
		);

		let _ = std::fs::remove_dir_all(&Dir);

		std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

		std::fs::write(&Path, "class X {}\n").unwrap();

		let Report = Files(&Dir, false);

		assert_eq!(Report.Written.len(), 0);

		assert_eq!(Report.Unchanged, 1);

		assert_eq!(
			std::fs::read_to_string(&Path).unwrap(),
			"class X {}\n",
			"the module is untouched"
		);

		let _ = std::fs::remove_dir_all(&Dir);
	}

	/// The electron scanner gets the manifest fallback once, after its class.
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
				"{ElectronImportAnchor}let ExtensionsScannerService = class {{}};\n{ElectronExportAnchor}registerSingleton();\n"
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
				> Text.find("let ExtensionsScannerService = class").unwrap(),
			"the patch lands after the class binding"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second run is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}

	/// An electron scanner carrying the plain-comment marker is repaired, not
	/// doubled.
	#[test]
	fn electron_scanner_legacy_marker_is_repaired() {
		let Dir = std::env::temp_dir().join(format!(
			"rest-builtin-rewrite-electron-legacy-{}",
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
				"{ElectronImportAnchor}let ExtensionsScannerService = class {{}};\n{ElectronExportAnchor}\n{ElectronMarker_Legacy}\nconst stale = true;\n"
			),
		)
		.unwrap();

		let First = Files(&Dir, false);

		assert_eq!(First.Written.len(), 1, "first run repairs the wrapper");

		let Text = std::fs::read_to_string(&Path).unwrap();

		assert!(Text.contains(ElectronMarker));

		assert!(!Text.contains(ElectronMarker_Legacy));

		assert!(!Text.contains("const stale = true;"));

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second run is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}
}
