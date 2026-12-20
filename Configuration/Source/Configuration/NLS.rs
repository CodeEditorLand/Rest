//! # Configuration::NLS: the localization options
//!
//! ## Contract
//!
//! - `Struct`: the source language, the output directory, whether translations
//!   are inlined, the key pattern and the languages to generate.
//! - `Struct::Fn() -> Self`: the default options - `SourceLang` and `Languages`
//!   are `en`, `OutputDir` is `out/nls`, `KeyPattern` is `*.nls.*`, `Inline` is
//!   `false`.
//! - Refuses an inlined translation by default: `Inline` is `false` unless set
//!   (mechanism: `Default`).
//!
//! ## Limits
//!
//! - `OutputDir` is a plain string: nothing checks that it stays inside the
//!   build's output directory.

/// The localization options.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The source language (default: `en`).
	pub SourceLang:String,

	/// The directory generated bundles are written to.
	pub OutputDir:String,

	/// Inline the translations into the output.
	pub Inline:bool,

	/// The file pattern a localization key carries.
	pub KeyPattern:String,

	/// The languages to generate.
	pub Languages:Vec<String>,
}

impl Default for Struct {

	fn default() -> Self {
		Self {
			Inline:false,

			KeyPattern:"*.nls.*".to_string(),

			Languages:vec!["en".to_string()],

			OutputDir:"out/nls".to_string(),

			SourceLang:"en".to_string(),
		}
	}
}

impl Struct {

	/// The default localization options.
	pub fn Fn() -> Self { Self::default() }
}
