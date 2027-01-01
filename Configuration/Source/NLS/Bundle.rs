//! # NLS::Bundle: every string one language receives
//!
//! ## Contract
//!
//! - `NLSBundleRow`: a language code, the digest of its entries and the
//!   entries.
//! - `Struct::Fn(<Language>) -> Self`: a bundle for `<Language>` with no
//!   entries and an empty digest.
//! - `Add(&mut self, <Key>, <Value>)`: appends one entry with no comment.
//! - `Compute(&mut self)`: seals `Hash` as the lowercase 16-character FNV-1a
//!   64-bit hex digest (`Hosted::Digest::Fnv64`) of the entry keys and values
//!   in order.
//! - `MUST` compute the digest from entries, not from a clock (mechanism:
//!   `Hosted::Digest::Fnv64` over keys and values).
//! - Refuses an implicit language: `Fn` requires one (mechanism: parameter).
//!
//! ## Limits
//!
//! - Allows an empty bundle; it seals to the empty digest.
//! - The digest is a 64-bit non-cryptographic FNV-1a value, stable across Rust
//!   releases; use `Hosted::Digest::Bytes` when cryptographic integrity is
//!   required.
//! - Does not sort entries before hashing; insertion order affects `Hash`.
//!
//! Because: a language's strings are written as one file and read as one
//! file; the digest lets a consumer skip a bundle whose source has not
//! changed.

pub mod Add;

pub mod Compute;

pub mod New;

/// Every string one language receives.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NLSBundleRow {
	/// The language code (for example `en`, `de`, `fr`).
	pub Language: String,

	/// The digest of the entries.
	pub Hash: String,

	/// The entries.
	pub Entries: Vec<Entry::NLSEntryRow>,
}

use crate::NLS::Entry;
