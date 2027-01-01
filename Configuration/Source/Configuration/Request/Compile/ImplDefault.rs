//! # Configuration::Request::Compile::ImplDefault: the compile request defaults
//!
//! ## Contract
//!
//! - `Default`: `Config` is the compiler default, `Entry` and `Exclude` empty,
//!   `Output` `out`, `Pattern` `.ts` and `Separator` the host separator.
//! - `MUST` use the host's separator: `Default` sets `Separator` to
//!   `std::path::MAIN_SEPARATOR`, because the roots were composed with
//!   `Path::join`.
//!
//! ## Limits
//!
//! - The struct does not discover a root; `Entry` is passed in by the caller.

impl Default for RequestCompileRow {
	fn default() -> Self {
		Self {
			Config: Compiler::RequestCompilerRow::default(),

			Entry: vec![],

			Exclude: vec![],

			Output: "out".to_string(),

			// A suffix, not a glob: the walker tests `path.ends_with(Pattern)`.
			// The glob spelling that stood here matched no path at all, so a
			// caller taking these defaults compiled nothing and was told it
			// succeeded.
			Pattern: ".ts".to_string(),

			// The host's separator, not `/`: the roots are composed with
			// `Path::join`, so splitting them on `/` splits in the wrong place
			// wherever the host's separator is not `/`.
			Separator: std::path::MAIN_SEPARATOR,
		}
	}
}

use crate::Configuration::Request::Compiler;
use super::RequestCompileRow;
