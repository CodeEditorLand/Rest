//! # Bundle::Builder::Query::Digest: the entry-list digest
//!
//! ## Contract
//!
//! - `Digest(&self) -> String`: a digest of the entry list, for cache
//!   invalidation.
//!
//! ## Limits
//!
//! - It is a digest of the entry paths, not of the output bytes.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use super::super::Struct;

impl Struct {
	/// A digest of the entry list, for cache invalidation.
	pub(in crate::Bundle::Builder) fn Digest(&self) -> String {
		let mut Hasher = DefaultHasher::new();

		for Each in &self.Config.Entries {
			Each.hash(&mut Hasher);
		}

		format!("{:x}", Hasher.finish())
	}
}
