//! # Configuration::Stage::NLS::ImplDefault: the localization option defaults
//!
//! ## Contract
//!
//! - `Default`: `SourceLang` and `Languages` are `en`, `OutputDir` is
//!   `out/nls`, `KeyPattern` is `*.nls.*`, `Inline` is `false`.
//!
//! ## Limits
//!
//! - `OutputDir` is a plain string.

impl Default for StageNLS {
	fn default() -> Self {
		Self {
			Inline: false,

			KeyPattern: "*.nls.*".to_string(),

			Languages: vec!["en".to_string()],

			OutputDir: "out/nls".to_string(),

			SourceLang: "en".to_string(),
		}
	}
}

use super::StageNLS;
