//! # Extension: derive the extension manifest from the trees
//!
//! ## Contract
//!
//! - `Fn(&Layout::RestLayoutRow) -> Result<()>`: scans the built-in extension root and
//!   the user roots (`~/.land`, `~/.fiddee`, `~/.vscode`), resolves
//!   `package.nls.json` placeholders, keeps the first extension for each id,
//!   and writes `<Target>/extensions.manifest.json` with the extensions sorted
//!   by id and paths slash-normalised, with a printed count. Each row carries
//!   the `Land.ExtensionManifest/1` normalized typed row owned by
//!   `Hosted::ExtensionManifest` (no raw `package.json` manifest).
//! - `Roots(&Path, <Entry>) -> Option<(PathBuf, PathBuf)>`: maps an `out/...`
//!   or `<Prefix>/out/...` entry to its `src/` and `out/` roots; any other
//!   entry (such as a `dist/` bundle) answers `None`.
//! - `Compile(&Layout::RestLayoutRow) -> Result<()>`: compiles every built-in
//!   extension whose manifest declares a per-file `out/` `main` or `browser`
//!   entry from its `src/` tree, counting already-built, missing and bundled
//!   extensions.
//! - `Browser(&Path) -> Result<usize>`: bundles every declared
//!   `dist/browser/...` browser entry from the per-file module the compiler
//!   emitted under `out/`, so the Web Worker extension host finds the entry its
//!   manifest names.
//! - `Webview(&Path) -> Result<usize>`: bundles the notebook renderer and
//!   preview scripts the shipped built-ins declare from their TypeScript
//!   sources (`renderer-out/`, `notebook-out/`, `media/index.js`) and stages
//!   the simple-browser codicon assets beside its script.
//! - `Builtin(&Layout::RestLayoutRow) -> Result<()>`: stages the marketplace built-ins
//!   `product.json` pins (`builtInExtensions`) into the extensions root from a
//!   SHA-256-verified cache archive or the configured gallery, before the
//!   manifest scan runs.
//! - `MUST` keep the first root's id: a later root cannot displace an id
//!   already seen (mechanism: `BBTreeSet::insert`).
//! - Refuses read, JSON or compile failures with an error (mechanism:
//!   `anyhow::Result`/`?`); an unreadable extension root contributes no
//!   extensions.
//!
//! ## Limits
//!
//! - Built-in extensions whose directory is in
//!   `Artifact::Server::Candidate::Excluded()` are skipped in the manifest.
//! - A built-in extension's recorded path is `<Extension>/<dir>` relative to
//!   the app root, not the staging path.
//! - An extension directory without a readable or parseable `package.json`, or
//!   without an `id`/`name`, is skipped by `Scan` without a diagnostic.
//!
//! Because: the manifest is derived from the roots the build actually produced,
//! in one process, rather than from a consumer-supplied path read one file at a
//! time.

/// The built-in extension rows derived from the pinned manifests.
pub mod Catalog;

/// The extension manifest derivation and its helpers.
pub mod Compile;

/// Bundling of the declared browser entry points.
pub mod Browser;

/// Bundling of the declared notebook renderer and preview scripts.
pub mod Webview;

/// The manifest derivation leaves.
pub mod Manifest;

/// Shared canonical tree archive codec for extension compile and package
/// caches.
pub mod Tree_Archive;

/// Placement of the runtime packages the built-ins import.
pub mod Packages;

/// Staging of the marketplace built-ins `product.json` pins.
pub mod Builtin;
