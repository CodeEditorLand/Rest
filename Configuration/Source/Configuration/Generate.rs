//! # Configuration::Generate: the code generator options
//!
//! ## Contract
//!
//! - `Struct`: what the OXC code generator is told: `Minify`, `SourceMap`,
//!   `SourceMapName` and `Comments`.
//! - `Struct::Fn(&Compiler::Struct) -> Self`: copies `Minify`, `SourceMap` and
//!   `Comments` from the compiler options and leaves `SourceMapName` empty.
//! - `MUST` copy the three flags from the compiler options rather than fix them
//!   here (mechanism: field assignment in `Fn`).
//! - Refuses a comment mode derived from the target: `Comments` is an explicit
//!   field (mechanism: struct field).
//!
//! ## Limits
//!
//! - `SourceMapName` is never derived here; an empty name means the generator
//!   derives the map path from the output file name.
//! - `Default` sets `Minify`, `SourceMap` and `Comments` to `false`; only
//!   `Struct::Fn` copies them from the compiler options.

use crate::Configuration::Compiler;

/// The code generator options.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Minify the generated output.
	pub Minify:bool,

	/// Rename `#private` class members to short names after codegen.
	pub Mangle:bool,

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
			Comments:false,

			Minify:false,

			Mangle:false,

			SourceMap:false,

			SourceMapName:String::new(),
		}
	}
}

impl Struct {
	/// Derive the generator options from the compiler options.
	pub fn Fn(Config:&Compiler::Struct) -> Self {
		Self {
			Comments:Config.Comments,

			Minify:Config.Minify,

			Mangle:Config.Mangle,

			SourceMap:Config.SourceMap,

			SourceMapName:String::new(),
		}
	}
}
