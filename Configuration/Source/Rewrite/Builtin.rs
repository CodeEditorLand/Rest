//! # Rewrite::Builtin: builtin extensions scanned from the shipped manifest
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/workbench/services/extensionManagement/browser/
//!   builtinExtensionsScannerService.js` under `Root` so
//!   `scanBuiltinExtensions()` loads the 80 builtin extension rows from the
//!   shipped `extensions.manifest.json` (fetched at
//!   `FileAccess.asBrowserUri("vs/../../extensions.manifest.json")` or read
//!   from `globalThis.__LAND_BUILTIN_EXTENSIONS__`) when the constructor found
//!   none (the built workbench path, where `environmentService.isBuilt` yields
//!   `bundledExtensions = []`).
//! - `MUST` be marker-guarded (`/* LAND_BUILTIN_EXTENSIONS_MANIFEST */`) and
//!   idempotent: a module that already carries the marker, or does not carry
//!   the exact original method text, is reported `Unchanged`.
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
//! - Owns one module; other extension-scan paths (user extensions, gallery) are
//!   untouched.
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

/// Rewrite the builtin extensions scanner under `Root` to read the manifest.
pub fn Files(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join(
		"vs/workbench/services/extensionManagement/browser/builtinExtensionsScannerService.js",
	);

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) || !Text.contains(Original) {
		return Report { Written:Vec::new(), Unchanged:1 };
	}

	let Next = Text.replacen(Original, Replacement, 1);

	if std::fs::write(&Path, Next).is_ok() {
		Report { Written:vec![Path], Unchanged:0 }
	} else {
		Report::default()
	}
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
}
