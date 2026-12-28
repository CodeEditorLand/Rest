//! # Bundle::Manifest::Write: write one manifest
//!
//! ## Contract
//!
//! - `Write(&Path, &Self) -> Result<()>`: writes one manifest as pretty JSON
//!   with a trailing newline.
//! - Refuses a serialise or write failure as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - It does not create the parent directory.

impl Struct {

	/// Write one manifest as pretty JSON with a trailing newline.
	pub fn Write(At:&Path, Manifest:&Self) -> Result<()> {
		let Text = serde_json::to_string_pretty(Manifest)
			.map_err(|Each| anyhow!("manifest serialise: {Each}"))?;

		std::fs::write(At, format!("{Text}\n"))
			.map_err(|Each| anyhow!("manifest write {}: {Each}", At.display()))
	}
}

use std::path::Path;

use anyhow::{Result, anyhow};

use super::Model::Manifest::Struct;
