//! # NLS::Bundle::Compute: seal the digest of the entries
//!
//! ## Contract
//!
//! - `Compute(&mut self)`: seals `Hash` as the lowercase hex `DefaultHasher`
//!   digest of the entry keys and values in order.
//! - `MUST` compute the digest from entries, not from a clock (mechanism:
//!   `DefaultHasher` over keys and values).
//!
//! ## Limits
//!
//! - The digest is a 64-bit `DefaultHasher` value, not cryptographic and not
//!   guaranteed stable across Rust releases.
//! - Does not sort entries before hashing; insertion order affects `Hash`.

impl Struct {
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

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use super::Struct;
