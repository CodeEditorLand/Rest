//! # Test::Build::Extension::Row::File_Row: one verbatim copied extension fixture or runner file
//!
//! ## Contract
//!
//! - `Struct`: `Path`, `SHA256`, `Bytes`.
//!
//! ## Limits
//!
//! - Public data row only; no behavior.

/// One verbatim copied extension fixture or runner file.
pub struct Struct {
	pub Path: String,

	pub SHA256: String,

	pub Bytes: u64,
}
