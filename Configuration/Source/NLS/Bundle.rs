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

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
};

use crate::NLS::Entry;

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

impl Struct {

	/// A bundle for the given language.
	pub fn Fn(Language:&str) -> Self {
		Self {
			Entries:Vec::new(),

			Hash:String::new(),

			Language:Language.to_string(),
		}
	}

	/// Add one entry.
	pub fn Add(&mut self, Key:impl Into<String>, Value:impl Into<String>) {
		self.Entries.push(Entry::Struct {
			Comment:None,

			Key:Key.into(),

			Value:Value.into(),
		});
	}

	/// Seal the digest of the current entries.
	pub fn Compute(&mut self) {
		let mut Hasher = DefaultHasher::new();

		for Each in &self.Entries {
			Each.Key.hash(&mut Hasher);

			Each.Value.hash(&mut Hasher);
		}

		self.Hash = format!("{:x}", Hasher.finish());
	}
}
