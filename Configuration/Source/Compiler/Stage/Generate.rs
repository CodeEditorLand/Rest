//! # Compiler::Stage::Generate: a transformed AST to JavaScript text
//!
//! ## Contract
//!
//! - `Struct { Code, Map }`: the generated JavaScript and the optional source
//!   map JSON.
//! - `Fn(<Inputs>) -> Result<Struct, String>`: runs OXC codegen with the
//!   comment and minify options and, when `SourceMap` is set, a source-map path
//!   derived from `SourceMapName` or the output file name, with the path
//!   rendered with `/` separators in the map.
//! - `MUST` emit the generator's own text: no textual class-field rewrite is
//!   applied (mechanism: direct `Codegen::build`).
//! - `MUST` map `Comments` to `CommentOptions::default()` or `disabled()`
//!   explicitly (mechanism: `match Config.Comments`).
//!
//! ## Limits
//!
//! - The only error branch is a refused `SourceMapName`: it must be a plain
//!   file name (no path separator, `..` or NUL), otherwise `Err` is returned.
//! - `_Allocator` is accepted for the pipeline signature and unused.

pub mod Fn;

/// What one code generation produced: the JavaScript text and the optional
/// source map.
pub struct StageGenerateRow {
	/// The emitted JavaScript.
	pub Code: String,

	/// The source map, when one was requested.
	pub Map: Option<String>,
}
