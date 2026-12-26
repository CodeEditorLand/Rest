//! # Bundle::Manifest::Hash::File: the length and SHA-256 hex of one file
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Result<(u64, String)>`: the byte length and lowercase
//!   SHA-256 hex digest of one file.
//! - Refuses an unreadable file with `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - Reads the whole file into memory.

/// The byte length and lowercase SHA-256 hex digest of one file.
pub fn Fn(Path:&Path) -> Result<(u64, String)> {

	let Bytes = std::fs::read(Path)
		.map_err(|Each| anyhow!("read {}: {Each}", Path.display()))?;

	Ok((Bytes.len() as u64, Hash_Bytes::Fn(&Bytes)))
}

use std::path::Path;

use anyhow::{Result, anyhow};

use super::Bytes as Hash_Bytes;
