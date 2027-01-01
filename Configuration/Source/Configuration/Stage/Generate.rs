//! # Configuration::Stage::Generate: the code generator options
//!
//! ## Contract
//!
//! - `StageGenerateRowType`: what the OXC code generator is told: `Minify`,
//!   `SourceMap`, `SourceMapName` and `Comments`.
//! - `Struct::Fn(&Compiler::RequestCompilerRow) -> Self`: copies `Minify`,
//!   `SourceMap` and `Comments` from the compiler options and leaves
//!   `SourceMapName` empty.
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

pub mod Fn;

pub mod ImplDefault;

/// The code generator options.
#[derive(Debug, Clone)]
pub struct StageGenerateRowType {
	/// Minify the generated output.
	pub Minify: bool,

	/// Rename `#private` class members to short names after codegen.
	pub Mangle: bool,

	/// Produce a source map.
	pub SourceMap: bool,

	/// The source map's file name, without its extension.
	pub SourceMapName: String,

	/// Preserve comments in the generated output.
	pub Comments: bool,
}
