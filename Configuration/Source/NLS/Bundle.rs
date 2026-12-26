//! # NLS::Bundle: every string one language receives
//!
//! ## Contract
//!
//! - `Struct`: a language code, the digest of its entries and the entries.
//! - `Struct::Fn(<Language>) -> Self`: a bundle for `<Language>` with no
//!   entries and an empty digest.
//! - `Add(&mut self, <Key>, <Value>)`: appends one entry with no comment.
//! - `Compute(&mut self)`: seals `Hash` as the lowercase hex `DefaultHasher`
//!   digest of the entry keys and values in order.
//! - `MUST` compute the digest from entries, not from a clock (mechanism:
//!   `DefaultHasher` over keys and values).
//! - Refuses an implicit language: `Fn` requires one (mechanism: parameter).
//!
//! ## Limits
//!
//! - Allows an empty bundle; it seals to the empty digest.
//! - The digest is a 64-bit `DefaultHasher` value, not cryptographic and not
//!   guaranteed stable across Rust releases.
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
pub struct Struct {

	/// The language code (for example `en`, `de`, `fr`).
	pub Language:String,

	/// The digest of the entries.
	pub Hash:String,

	/// The entries.
	pub Entries:Vec<Entry::Struct>,
}

use crate::NLS::Entry;
