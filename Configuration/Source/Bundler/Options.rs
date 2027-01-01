//! # Bundler::Options: one Rolldown bundle request

/// One Rolldown bundle request.
pub struct BundlerOptionsRow {
	/// Working directory for resolution.
	pub CWD: Option<PathBuf>,

	/// Entry files.
	pub Entries: Vec<PathBuf>,

	/// Optional output names parallel to `Entries` (`None` derives the name
	/// from the entry path, as Rolldown does when no name is given). A named
	/// entry writes `<name>.js` (or the `EntryFileNames` template) under
	/// `OutDir`, so a multi-entry build can emit upstream's flat entry names
	/// instead of mirroring the source directory layout.
	pub EntryNames: Vec<Option<String>>,

	/// Output directory (multi-entry or when `OutFile` is absent).
	pub OutDir: Option<PathBuf>,

	/// Output file (single entry).
	pub OutFile: Option<PathBuf>,

	/// Output format; `None` keeps Rolldown's default (ESM).
	pub Format: Option<OutputFormat>,

	/// Target platform.
	pub Platform: Option<Platform>,

	/// Target environment for Rolldown's transform (for example `esnext` or
	/// `es2015`); `None` keeps Rolldown's default (`esnext`).
	pub Target: Option<String>,

	/// Minify the output.
	pub Minify: bool,

	/// Tree shake unused code.
	pub TreeShaking: bool,

	/// Modules that are never bundled.
	pub External: Vec<String>,

	/// Also leave every bare package specifier external (keep relative
	/// imports internal). Used when converting an already-emitted module tree
	/// without pulling its `node_modules` dependencies into the output.
	pub ExternalBare: bool,

	/// Source map mode.
	pub SourceMap: Option<SourceMapType>,

	/// `(specifier prefix, replacement)` aliases.
	pub Alias: Vec<(String, String)>,

	/// Entry file name template (for example `[name].js`).
	pub EntryFileNames: Option<String>,

	/// Compile-time defines (`name`, replacement expression text).
	pub Define: Vec<(String, String)>,

	/// Extra module-type overrides keyed by file extension (for example
	/// `.wasm` -> `rolldown::ModuleType::Dataurl`).
	pub ModuleTypes: Vec<(String, rolldown::ModuleType)>,

	/// Banner text prepended to the bundle.
	pub Banner: Option<String>,

	/// Keep function names when minifying.
	pub KeepNames: bool,

	/// Whether dynamic imports may become separate chunks; `None` inlines
	/// them when `OutFile` is set (single-file output) and keeps Rolldown's
	/// default (enabled) otherwise.
	pub CodeSplitting: Option<bool>,

	/// Emit one output module per input module instead of bundling.
	pub PreserveModules: bool,

	/// Root that preserved-module output paths are made relative to.
	pub PreserveModulesRoot: Option<String>,
}

pub mod New;

use std::path::PathBuf;

use rolldown::{OutputFormat, Platform, SourceMapType};
