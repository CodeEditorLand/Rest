//! # Bundle::Manifest::Hash::File: the length and SHA-256 hex of one file
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Result<(u64, String)>`: the byte length and lowercase
//!   SHA-256 hex digest of one file, streamed in bounded chunks through
//!   `Hosted::Digest::Stream::Read`.
//! - Refuses an unreadable file with `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - Streams the file; the digest and byte length are identical to
//!   `Hosted::Digest::Bytes` over the same raw bytes.

/// The byte length and lowercase SHA-256 hex digest of one file.
pub fn Fn(Path: &Path) -> Result<(u64, String)> {

	let (SHA256, Bytes) = Hosted::Digest::Stream::Read(Path)
		.map_err(|Each| anyhow!("read {}: {Each}", Path.display()))?;

	Ok((Bytes, SHA256))
}

use std::path::Path;

use anyhow::{Result, anyhow};
