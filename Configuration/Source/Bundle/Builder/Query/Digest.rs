//! # Bundle::Builder::Query::Digest: the entry-list digest
//!
//! ## Contract
//!
//! - `Digest(&self) -> String`: the FNV-1a 64-bit lowercase hex digest
//!   (`Hosted::Digest::Fnv64`) of the entry paths in order, for cache
//!   invalidation.
//!
//! ## Limits
//!
//! - It is a digest of the entry paths, not of the output bytes.

impl BundleBuilder {

	/// A digest of the entry list, for cache invalidation.
	pub(in crate::Bundle::Builder) fn Digest(&self) -> String {
		let mut Material: Vec<u8> = Vec::new();

		for Each in &self.Config.Entries {
			Material.extend_from_slice(&(Each.len() as u64).to_be_bytes());

			Material.extend_from_slice(Each.as_bytes());
		}

		Hosted::Digest::Fnv64::Fn(&Material)
	}
}

use super::super::BundleBuilder;
