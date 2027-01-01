//! # Configuration::Stage::Generate::ImplDefault: the generator option defaults
//!
//! ## Contract
//!
//! - `Default`: `Minify`, `Mangle`, `SourceMap` and `Comments` false,
//!   `SourceMapName` empty.
//!
//! ## Limits
//!
//! - Only `Fn` copies the flags from the compiler options.

impl Default for StageGenerateRowType {
	fn default() -> Self {
		Self {
			Comments: false,

			Minify: false,

			Mangle: false,

			SourceMap: false,

			SourceMapName: String::new(),
		}
	}
}

use super::StageGenerateRowType;
