//! # Configuration::Stage::Bundle::ImplDefault: the bundler option defaults
//!
//! ## Contract
//!
//! - `Default`: `Mode` is `SingleFile`, `Format` `esmodule`, `Platform`
//!   `browser`, `OutputDir` `out`, `OutputFile` `{name}.js`, `SourceMap` and
//!   `TreeShaking` true, `Target` `esnext`, and every list/flag off.
//!
//! ## Limits
//!
//! - It is the standalone default; the builder applies it verbatim.

impl Default for StageBundleRow {
	fn default() -> Self {
		Self {
			Declarations: false,

			Entries: Vec::new(),

			Externals: Vec::new(),

			Format: "esmodule".to_string(),

			Alias: Vec::new(),

			Banner: None,

			Define: Vec::new(),

			InlineSourceMap: false,

			KeepNames: false,

			Minify: false,

			Mode: Mode::BundleModeEnum::SingleFile,

			OutputDir: "out".to_string(),

			OutputFile: "{name}.js".to_string(),

			Platform: "browser".to_string(),

			SourceMap: true,

			SplitChunks: false,

			Target: "esnext".to_string(),

			TreeShaking: true,

			Watch: false,
		}
	}
}

use crate::Bundle::Mode;
use super::StageBundleRow;
