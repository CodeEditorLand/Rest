//! # NLS::Entry: one localizable string
//!
//! ## Contract
//!
//! - `NLSEntryRow`: a key, its value in one language, and an optional
//!   translator comment.
//! - `MUST` carry a non-optional `Key` and `Value`; the type has no language
//!   field, so the language belongs to the owning bundle.
//! - Refuses a nested structure: the entry is three flat fields (mechanism:
//!   type).
//!
//! ## Limits
//!
//! - Does not validate that `Key` or `Value` is non-empty.
//! - `Comment` is optional; the metadata writer omits it when it is `None`.
//!
//! Because: extraction, generation and metadata all speak the same three
//! fields.

/// One localizable string.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NLSEntryRow {
	/// The key that identifies this string.
	pub Key: String,

	/// The string in this bundle's language.
	pub Value: String,

	/// A note for translators.
	pub Comment: Option<String>,
}
