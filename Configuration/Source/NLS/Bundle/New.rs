//! # NLS::Bundle::New: a bundle for one language
//!
//! ## Contract
//!
//! - `Fn(<Language>) -> Self`: a bundle for `<Language>` with no entries and an
//!   empty digest.
//! - Refuses an implicit language: `Fn` requires one (mechanism: parameter).
//!
//! ## Limits
//!
//! - Allows an empty bundle; it seals to the empty digest.

impl NLSBundleRow {
	/// A bundle for the given language.
	pub fn Fn(Language: &str) -> Self {
		Self {
			Entries: Vec::new(),

			Hash: String::new(),

			Language: Language.to_string(),
		}
	}
}

use super::NLSBundleRow;
