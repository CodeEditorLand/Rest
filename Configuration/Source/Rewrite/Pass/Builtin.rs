//! # Rewrite::Pass::Builtin: builtin extensions scanned from the shipped manifest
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
//!     the first candidate root whose `extensions.manifest.json` parses as a
//!     manifest: `globalThis.__LAND_BUILTIN_EXTENSIONS_ROOT__`, the bundled
//!     shell root `/Static` (`Maintain` materializes
//!     `Static/extensions.manifest.json` and `Static/extensions/`), or the
//!     upstream `FileAccess.asBrowserUri("vs/../../extensions.manifest.json")`
//!     convention, or read from `globalThis.__LAND_BUILTIN_EXTENSIONS__`) when
//!     the constructor found none (the built workbench path, where
//!     `environmentService.isBuilt` yields `bundledExtensions = []`). Rows are
//!     rooted at the same candidate so their `location` points at the
//!     extensions the host actually serves;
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
//!   (mechanism: OXC `MethodDefinition` span replace), is reported `Unchanged`.
//!   The electron wrapper is appended after the module body (after `let
//!   ExtensionsScannerService = class`), because it touches
//!   `ExtensionsScannerService.prototype` and a top-level `let` is in its
//!   temporal dead zone before the class declaration runs; a marker found
//!   before the class declaration is repaired by stripping and re-appending.
//!   The plain-comment electron marker an earlier build wrote is still located,
//!   so a live tree carrying the old wrapper is repaired, not doubled.
//! - `MUST` map each manifest row `{id, normalized, path}` whose
//!   `normalized.schema` is `Land.ExtensionManifest/1` to the same
//!   `IScannedBuiltinExtension` shape the dev path builds (`identifier: {id}`,
//!   `location = joinPath(parent of builtinExtensionsPath, row.path)` since
//!   `row.path` already includes the `extensions/` segment, `type:
//!   ExtensionType.System`, `isBuiltin: true`, `manifest` projected from the
//!   normalized typed row (declared activation events preserved),
//!   `targetPlatform: TargetPlatform.WEB`, `validations: []`, `isValid: true`,
//!   `preRelease: false`). A raw `manifest` field is never consumed.
//! - `MUST` swallow a fetch/parse error through `this.logService.error` so the
//!   scanner still resolves with the promises it has.
//! - Refuses a missing module or a skip by returning `Report::default()`
//!   (mechanism: `if let Ok(Text) = ...`); a failed write is recorded in
//!   `Report.Refused` instead of being swallowed.
//!
//! ## Limits
//!
//! - Owns two modules; other extension-scan paths (user extensions, gallery)
//!   are untouched.
//! - The manifest must be reachable at the workbench origin
//!   (`extensions.manifest.json`, placed by
//!   `Maintain::Build::Mountain::Tauri`).

pub mod Result;

pub mod Constants;

pub mod Program;

#[cfg(test)]
#[path = "Builtin/Tests/Tests.rs"]
mod Tests;
