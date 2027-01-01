//! # NLS::Bundle::Compute: seal the digest of the entries
//!
//! ## Contract
//!
//! - `Compute(&mut self)`: seals `Hash` as the lowercase 16-character FNV-1a
//!   64-bit hex digest (`Hosted::Digest::Fnv64`) of the length-prefixed entry
//!   keys and values in order.
//! - `MUST` compute the digest from entries, not from a clock (mechanism:
//!   `Hosted::Digest::Fnv64` over keys and values).
//!
//! ## Limits
//!
//! - The digest is a 64-bit non-cryptographic FNV-1a value, stable across Rust
//!   releases; use `Hosted::Digest::Bytes` when cryptographic integrity is
//!   required.
//! - Does not sort entries before hashing; insertion order affects `Hash`.

impl NLSBundleRow {

	/// Seal the digest of the current entries.
	pub fn Compute(&mut self) {
		let mut Material:Vec<u8> = Vec::new();

		for Each in &self.Entries {
			Material.extend_from_slice(&(Each.Key.len() as u64).to_be_bytes());

			Material.extend_from_slice(Each.Key.as_bytes());

			Material
				.extend_from_slice(&(Each.Value.len() as u64).to_be_bytes());

			Material.extend_from_slice(Each.Value.as_bytes());
		}

		self.Hash = Hosted::Digest::Fnv64::Fn(&Material);
	}
}

use super::NLSBundleRow;
