//! # NLS::Bundle: every string one language receives
//!
//! ## What this is
//!
//! A language, the digest of its entries, and the entries themselves, with
//! the two operations a caller needs: add one, and seal the digest.
//!
//! ## Why it exists
//!
//! A language's strings are written as one file and read as one file. The
//! digest lets a consumer skip a bundle whose source has not changed, and
//! it is computed from the entries rather than from a clock, so the same
//! input always seals to the same value.
//!
//! ## What it refuses
//!
//! - A timestamp as identity: the digest is a hash of the keys and values.
//! - An implicit language: `Fn` requires one.
//! - A silent empty bundle: an empty entry list is allowed, and seals to the
//!   empty digest.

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
			Language:Language.to_string(),

			Hash:String::new(),

			Entries:Vec::new(),
		}
	}

	/// Add one entry.
	pub fn Add(&mut self, Key:impl Into<String>, Value:impl Into<String>) {
		self.Entries.push(Entry::Struct {
			Key:Key.into(),

			Value:Value.into(),

			Comment:None,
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
