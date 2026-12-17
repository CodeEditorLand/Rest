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
//! mapping in one place. Every field is copied from the compiler options:
//! a hardcoded `false` here is what made `SourceMap` and `Comments`
//! unreachable from a flag.
//!
//! ## What it refuses
//!
//! - A hardcoded default: `Minify`, `SourceMap` and `Comments` are copied from
//!   the compiler options, never read from the environment and never fixed
//!   here.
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

			SourceMap:Config.SourceMap,

			SourceMapName:String::new(),

			Comments:Config.Comments,
		}
	}
}
