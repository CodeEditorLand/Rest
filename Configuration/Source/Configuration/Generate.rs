//! # Configuration::Generate: the code generator options
//!
//! ## What this is
//!
//! What the OXC code generator is told: minification, whether a source map
//! is produced, the map's name, and whether comments survive.
//!
//! ## Why it exists
//!
//! The generator's options are the only ones a caller could reasonably
//! want per build, and deriving them from the compiler options keeps the
//! mapping in one place. The map fields are present so the generator can
//! answer with a map as soon as the pipeline carries one.
//!
//! ## What it refuses
//!
//! - A second minification switch: `Minify` is copied from the compiler
//!   options, never read from the environment.
//! - A map without a name: `SourceMapName` is the file the map is written
//!   beside, and an empty name means the default.
//! - A comment mode derived from the target: `Comments` is explicit.

use crate::Configuration::Compiler;

/// The code generator options.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Minify the generated output.
	pub Minify:bool,

	/// Produce a source map.
	pub SourceMap:bool,

	/// The source map's file name, without its extension.
	pub SourceMapName:String,

	/// Preserve comments in the generated output.
	pub Comments:bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			Minify:false,

			SourceMap:false,

			SourceMapName:String::new(),

			Comments:false,
		}
	}
}

impl Struct {
	/// Derive the generator options from the compiler options.
	pub fn Fn(Config:&Compiler::Struct) -> Self {
		Self {
			Minify:Config.Minify,

			SourceMap:false,

			SourceMapName:String::new(),

			Comments:false,
		}
	}
}
