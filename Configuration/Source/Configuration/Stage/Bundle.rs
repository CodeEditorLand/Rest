//! # Configuration::Stage::Bundle: the bundler options
//!
//! ## Contract
//!
//! - `StageBundleRow`: the build mode, output directory and file pattern,
//!   source maps, minification, tree shaking, target, format, platform,
//!   declarations, watch, externals, entries, chunk splitting, aliases,
//!   compile-time defines, banner and name preservation.
//! - `Struct::Requires(&self) -> bool`: whether the mode needs actual bundling;
//!   forwards to `Bundle::Mode::Enum::Requires`.
//! - `Struct::Compiler(&self) -> Compiler::RequestCompilerRow`: the compiler
//!   options a bundled file is compiled under, with `Module` and `ModuleFormat`
//!   derived from `Format`.
//! - `MUST` treat `Entries` as the only entry list and `OutputFile` as the only
//!   output pattern: an empty `Entries` builds nothing.
//! - Refuses an implicit bundler fallback: Rolldown is
//!   `Bundle::Mode::Enum::Rolldown`, selected explicitly (mechanism: enum).
//!
//! ## Limits
//!
//! - `Struct::Compiler` fixes `Comments: false`, `EmitDecoratorsMetadata:
//!   true`, `ExperimentalDecorators: true` and `UseDefineForClassFields: false`
//!   regardless of the fields on this struct.
//! - `Format` is a free string; an unknown spelling parses to CommonJS.
//! - `Platform` is a free string; `Bundle::Rolldown` refuses an unknown
//!   spelling rather than guessing a platform.
//! - `Watch` is a request flag, not a watcher: `Mode::Watch` builds once
//!   through `Bundle::Builder` (`Watch` runs `Whole` once), because the
//!   vendored `rolldown` crate exposes no watcher API and no watcher feature;
//!   live watching is `CLI::Run::Build::Watch`, whose polling fallback is
//!   `Compiler::Lifecycle::Watch::Poll`.

pub mod Bundle;

pub mod Compiler;

pub mod ImplDefault;

pub mod Requires;

pub mod Rolldown;

pub mod SingleFile;

pub mod Watch;

/// The bundler options.
#[derive(Debug, Clone)]
pub struct StageBundleRow {
	/// The build mode.
	pub Mode: Mode::BundleModeEnum,

	/// The directory bundled files are written to.
	pub OutputDir: String,

	/// The output file pattern (for example `{name}.js`).
	pub OutputFile: String,

	/// Produce a source map.
	pub SourceMap: bool,

	/// Inline the source map in the output.
	pub InlineSourceMap: bool,

	/// Minify the output.
	pub Minify: bool,

	/// Remove unused code.
	pub TreeShaking: bool,

	/// Target environment (for example `esnext`).
	pub Target: String,

	/// Module format (`commonjs`, `esmodule`, `amd`, `umd`).
	pub Format: String,

	/// Target platform (`browser`, `node`, `neutral`).
	pub Platform: String,

	/// Emit declaration files.
	pub Declarations: bool,

	/// Request a watched build; the current builder runs one build and Rest's
	/// `CLI::Run::Build::Watch` owns the live loop.
	pub Watch: bool,

	/// Modules that are never bundled.
	pub Externals: Vec<String>,

	/// The entry points.
	pub Entries: Vec<String>,

	/// Split the output into chunks.
	pub SplitChunks: bool,

	/// `(specifier prefix, replacement)` aliases.
	pub Alias: Vec<(String, String)>,

	/// Compile-time defines (`name`, replacement expression text).
	pub Define: Vec<(String, String)>,

	/// Banner text prepended to the bundle.
	pub Banner: Option<String>,

	/// Keep function names when minifying.
	pub KeepNames: bool,
}

use crate::Bundle::Mode;
