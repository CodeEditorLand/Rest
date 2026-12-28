//! # Bundle::Manifest::Model::File: one declared manifest file
//!
//! ## Contract
//!
//! - `Struct`: one file declared by the manifest - path, kind, byte length and
//!   lowercase SHA-256 hex digest.
//!
//! ## Limits
//!
//! - The path is bundle-relative with `/` separators.

/// One file declared by the manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The bundle-relative path, with `/` separators.
	pub Path:String,

	/// The file kind (`entry`, `chunk`, `css`, `worker`, `wasm`, `nls`,
	/// `product`, `asset` or `sourcemap`).
	pub Kind:String,

	/// The file's byte length.
	pub Bytes:u64,

	/// The lowercase SHA-256 hex digest of the file's bytes.
	#[serde(rename = "sha256")]
	pub SHA256:String,
}

use serde::{Deserialize, Serialize};
