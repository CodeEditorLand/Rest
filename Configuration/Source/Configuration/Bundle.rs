//! # Configuration::Bundle: the bundler options
//!
//! ## Contract
//!
//! - `Struct`: the build mode, output directory and file pattern, source maps,
//!   minification, tree shaking, target, format, platform, declarations, watch,
//!   externals, entries, chunk splitting, aliases, compile-time defines, banner
//!   and name preservation.
//! - `Struct::Requires(&self) -> bool`: whether the mode needs actual bundling;
//!   forwards to `Bundle::Mode::Enum::Requires`.
//! - `Struct::Compiler(&self) -> Compiler::Struct`: the compiler options a
//!   bundled file is compiled under, with `Module` and `ModuleFormat` derived
//!   from `Format`.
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
//!   vendored `rolldown` crate exposes no watcher API; live watching is
//!   `CLI::Run::Watch`.

use crate::{Bundle::Mode, Configuration::Compiler};

/// The bundler options.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The build mode.
	pub Mode:Mode::Enum,

	/// The directory bundled files are written to.
	pub OutputDir:String,

	/// The output file pattern (for example `{name}.js`).
	pub OutputFile:String,

	/// Produce a source map.
	pub SourceMap:bool,

	/// Inline the source map in the output.
	pub InlineSourceMap:bool,

	/// Minify the output.
	pub Minify:bool,

	/// Remove unused code.
	pub TreeShaking:bool,

	/// Target environment (for example `esnext`).
	pub Target:String,

	/// Module format (`commonjs`, `esmodule`, `amd`, `umd`).
	pub Format:String,

	/// Target platform (`browser`, `node`, `neutral`).
	pub Platform:String,

	/// Emit declaration files.
	pub Declarations:bool,

	/// Request a watched build; the current builder runs one build and Rest's
	/// `CLI::Run::Watch` owns the live loop.
	pub Watch:bool,

	/// Modules that are never bundled.
	pub Externals:Vec<String>,

	/// The entry points.
	pub Entries:Vec<String>,

	/// Split the output into chunks.
	pub SplitChunks:bool,

	/// `(specifier prefix, replacement)` aliases.
	pub Alias:Vec<(String, String)>,

	/// Compile-time defines (`name`, replacement expression text).
	pub Define:Vec<(String, String)>,

	/// Banner text prepended to the bundle.
	pub Banner:Option<String>,

	/// Keep function names when minifying.
	pub KeepNames:bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			Declarations:false,

			Entries:Vec::new(),

			Externals:Vec::new(),

			Format:"esmodule".to_string(),

			Alias:Vec::new(),

			Banner:None,

			Define:Vec::new(),

			InlineSourceMap:false,

			KeepNames:false,

			Minify:false,

			Mode:Mode::Enum::SingleFile,

			OutputDir:"out".to_string(),

			OutputFile:"{name}.js".to_string(),

			Platform:"browser".to_string(),

			SourceMap:true,

			SplitChunks:false,

			Target:"esnext".to_string(),

			TreeShaking:true,

			Watch:false,
		}
	}
}

impl Struct {
	/// A single-file build; the current default.
	pub fn SingleFile() -> Self {
		Self { Mode:Mode::Enum::SingleFile, ..Default::default() }
	}

	/// A multi-file bundle.
	pub fn Bundle() -> Self {
		Self { Mode:Mode::Enum::Bundle, ..Default::default() }
	}

	/// A Rolldown build, selected explicitly.
	pub fn Rolldown() -> Self {
		Self { Mode:Mode::Enum::Rolldown, ..Default::default() }
	}

	/// A watched build.
	pub fn Watch() -> Self {
		Self { Mode:Mode::Enum::Watch, Watch:true, ..Default::default() }
	}

	/// Whether this configuration requires actual bundling.
	pub fn Requires(&self) -> bool { self.Mode.Requires() }

	/// The compiler options a bundled file is compiled under.
	pub fn Compiler(&self) -> Compiler::Struct {
		Compiler::Struct {
			Comments:false,

			EmitDecoratorsMetadata:true,

			ExperimentalDecorators:true,

			Generated:false,

			Minify:self.Minify,

			Mangle:false,

			Module:self.Format.clone(),

			ModuleFormat:crate::Configuration::ModuleFormat::Enum::Parse(
				&self.Format,
			),

			SourceMap:self.SourceMap,

			Target:self.Target.clone(),

			UseDefineForClassFields:false,
		}
	}
}
