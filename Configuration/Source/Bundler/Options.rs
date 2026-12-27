//! # Bundler::Options: one Rolldown bundle request

/// One Rolldown bundle request.
pub struct Struct {
	/// Working directory for resolution.
	pub Cwd:Option<PathBuf>,

	/// Entry files.
	pub Entries:Vec<PathBuf>,

	/// Output directory (multi-entry or when `OutFile` is absent).
	pub OutDir:Option<PathBuf>,

	/// Output file (single entry).
	pub OutFile:Option<PathBuf>,

	/// Output format; `None` keeps Rolldown's default (ESM).
	pub Format:Option<OutputFormat>,

	/// Target platform.
	pub Platform:Option<Platform>,

	/// Target environment for Rolldown's transform (for example `esnext` or
	/// `es2015`); `None` keeps Rolldown's default (`esnext`).
	pub Target:Option<String>,

	/// Minify the output.
	pub Minify:bool,

	/// Tree shake unused code.
	pub TreeShaking:bool,

	/// Modules that are never bundled.
	pub External:Vec<String>,

	/// Also leave every bare package specifier external (keep relative
	/// imports internal). Used when converting an already-emitted module tree
	/// without pulling its `node_modules` dependencies into the output.
	pub ExternalBare:bool,

	/// Source map mode.
	pub SourceMap:Option<SourceMapType>,

	/// `(specifier prefix, replacement)` aliases.
	pub Alias:Vec<(String, String)>,

	/// Entry file name template (for example `[name].js`).
	pub EntryFileNames:Option<String>,

	/// Compile-time defines (`name`, replacement expression text).
	pub Define:Vec<(String, String)>,

	/// Extra module-type overrides keyed by file extension (for example
	/// `.wasm` -> `rolldown::ModuleType::Dataurl`).
	pub ModuleTypes:Vec<(String, rolldown::ModuleType)>,

	/// Banner text prepended to the bundle.
	pub Banner:Option<String>,

	/// Keep function names when minifying.
	pub KeepNames:bool,

	/// Whether dynamic imports may become separate chunks; `None` inlines
	/// them when `OutFile` is set (single-file output) and keeps Rolldown's
	/// default (enabled) otherwise.
	pub CodeSplitting:Option<bool>,

	/// Emit one output module per input module instead of bundling.
	pub PreserveModules:bool,

	/// Root that preserved-module output paths are made relative to.
	pub PreserveModulesRoot:Option<String>,
}

pub mod New;

use std::path::PathBuf;

use rolldown::{OutputFormat, Platform, SourceMapType};
