//! # Configuration::Bundle: the bundler options
//!
//! ## What this is
//!
//! The mode, the output directory and file pattern, source maps,
//! minification, tree shaking, target, format, declarations, watch,
//! externals, entries and chunk splitting.
//!
//! ## Why it exists
//!
//! `Bundle::Builder` reads one value and nothing else, so a bundle is
//! reproducible from the struct that was passed. The mode decides which
//! build runs, and `Requires` is the one predicate the rest of the crate
//! asks about it.
//!
//! ## What it refuses
//!
//! - An implicit entry list: `Entries` is filled by the caller, and an empty
//!   list builds nothing.
//! - A second output pattern: `OutputFile` is the only pattern, and `{name}` is
//!   its only placeholder.
//! - A silent fallback to esbuild: that is `Bundle::Mode::Enum::Esbuild`,
//!   selected explicitly.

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

	/// Emit declaration files.
	pub Declarations:bool,

	/// Rebuild on change.
	pub Watch:bool,

	/// Modules that are never bundled.
	pub Externals:Vec<String>,

	/// The entry points.
	pub Entries:Vec<String>,

	/// Split the output into chunks.
	pub SplitChunks:bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			Mode:Mode::Enum::SingleFile,

			OutputDir:"out".to_string(),

			OutputFile:"{name}.js".to_string(),

			SourceMap:true,

			InlineSourceMap:false,

			Minify:false,

			TreeShaking:true,

			Target:"esnext".to_string(),

			Format:"esmodule".to_string(),

			Declarations:false,

			Watch:false,

			Externals:Vec::new(),

			Entries:Vec::new(),

			SplitChunks:false,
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

	/// An esbuild build, selected explicitly.
	pub fn Esbuild() -> Self {
		Self { Mode:Mode::Enum::Esbuild, ..Default::default() }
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
			Target:self.Target.clone(),

			Module:self.Format.clone(),

			EmitDecoratorsMetadata:true,

			ExperimentalDecorators:true,

			UseDefineForClassFields:false,

			Minify:self.Minify,

			ModuleFormat:crate::Configuration::ModuleFormat::Enum::Parse(
				&self.Format,
			),

			SourceMap:self.SourceMap,

			Comments:false,
		}
	}
}
