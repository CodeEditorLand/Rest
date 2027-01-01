//! # Configuration::Stage::Generate::Fn: generator options from the compiler
//!
//! ## Contract
//!
//! - `Fn(&Compiler::RequestCompilerRow) -> Self`: copies `Minify`, `SourceMap`
//!   and `Comments` from the compiler options and leaves `SourceMapName` empty.
//! - `MUST` copy the flags from the compiler options rather than fix them here
//!   (mechanism: field assignment in `Fn`).
//!
//! ## Limits
//!
//! - `SourceMapName` is never derived here; an empty name means the generator
//!   derives the map path from the output file name.

impl StageGenerateRowType {
	/// Derive the generator options from the compiler options.
	pub fn Fn(Config: &Compiler::RequestCompilerRow) -> Self {
		Self {
			Comments: Config.Comments,

			Minify: Config.Minify,

			Mangle: Config.Mangle,

			SourceMap: Config.SourceMap,

			SourceMapName: String::new(),
		}
	}
}

use crate::Configuration::Request::Compiler;
use super::StageGenerateRowType;
