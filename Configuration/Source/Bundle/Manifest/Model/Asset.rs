//! # Bundle::Manifest::Model::Asset: one copied runtime asset
//!
//! ## Contract
//!
//! - `ModelAsset`: one runtime asset copied from the compiled tree into the
//!   bundle
//!   - its bundle-relative `Path`, compiled-tree-relative `Source`, `Kind`,
//!   byte length and lowercase SHA-256 hex digest.
//!
//! ## Limits
//!
//! - Both paths are relative with `/` separators; `Path` is where the bundle
//!   serves the asset and `Source` is where it was read from.

/// One runtime asset copied from the compiled tree into the bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelAsset {
	/// The bundle-relative destination path, with `/` separators.
	pub Path: String,

	/// The compiled-tree-relative source path, with `/` separators.
	pub Source: String,

	/// The asset kind (`css`, `worker`, `wasm`, `nls`, `product` or `asset`).
	pub Kind: String,

	/// The file's byte length.
	pub Bytes: u64,

	/// The lowercase SHA-256 hex digest of the file's bytes.
	#[serde(rename = "sha256")]
	pub SHA256: String,
}

use serde::{Deserialize, Serialize};
