//! # NLS::Entry: one localizable string
//!
//! ## What this is
//!
//! A key, its value in one language, and the optional note a translator
//! reads.
//!
//! ## Why it exists
//!
//! A bundle is a list of these, and the metadata format is a map of them.
//! One shape means extraction, generation and metadata all speak the same
//! three fields.
//!
//! ## What it refuses
//!
//! - A missing key or value: both are mandatory.
//! - A language: the language belongs to the bundle that owns the entry, so one
//!   entry cannot claim a different one.
//! - A nested structure: the metadata writer flattens; the entry does not.

/// One localizable string.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// The key that identifies this string.
	pub Key:String,

	/// The string in this bundle's language.
	pub Value:String,

	/// A note for translators.
	pub Comment:Option<String>,
}
