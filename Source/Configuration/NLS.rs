//! # Configuration::NLS: the localization options
//!
//! ## What this is
//!
//! The source language, the output directory, whether translations are
//! inlined, the key pattern and the languages to generate.
//!
//! ## Why it exists
//!
//! `NLS::Extract`, `NLS::Replace` and `NLS::Generate` are three steps over
//! one set of choices. Holding them here means a caller states the language
//! set once and every step reads the same answer.
//!
//! ## What it refuses
//!
//! - A hard-coded language: `Languages` is the list, and `Fn` states the
//!   one-item default.
//! - An output path outside the build: `OutputDir` is relative to the
//!   build's output directory.
//! - An inlined translation by default: `Inline` is false unless asked.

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
			SourceLang:"en".to_string(),

			OutputDir:"out/nls".to_string(),

			Inline:false,

			KeyPattern:"*.nls.*".to_string(),

			Languages:vec!["en".to_string()],
		}
	}
}

impl Struct {
	/// The default localization options.
	pub fn Fn() -> Self {
		Self::default()
	}
}
