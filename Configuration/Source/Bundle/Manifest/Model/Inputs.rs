//! # Bundle::Manifest::Model::Inputs: the input identities
//!
//! ## Contract
//!
//! - `ModelInputs`: the input identities recorded by the manifest - source digest,
//!   cache key and logical entry.
//!
//! ## Limits
//!
//! - It records only those three identities.

/// The input identities recorded by the manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInputs {

	/// The compiled-source digest.
	pub SourceDigest: String,

	/// The cache key of this request and its inputs.
	pub CacheKey: String,

	/// The logical entry (`workbench`).
	pub Entry: String,
}

use serde::{Deserialize, Serialize};
