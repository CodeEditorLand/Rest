//! # Bundle::Manifest::Read: read and validate one manifest
//!
//! ## Contract
//!
//! - `Read(&Path) -> Result<Self>`: reads and parses one manifest and validates
//!   its schema.
//! - Refuses an unreadable or unparsable manifest or an unknown schema as
//!   `Err` (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It validates the schema only; file verification is `Verify`.

impl Struct {
	/// Read and validate one manifest's schema.
	pub fn Read(At:&Path) -> Result<Self> {
		let Text = std::fs::read_to_string(At).map_err(|Each| {
			anyhow!("manifest read {}: {Each}", At.display())
		})?;

		let Parsed:Self = serde_json::from_str(&Text).map_err(|Each| {
			anyhow!("manifest parse {}: {Each}", At.display())
		})?;

		if Parsed.Schema != Manifest_Schema::Const {
			bail!(
				"manifest schema `{}` is not `{}`",
				Parsed.Schema,
				Manifest_Schema::Const
			);
		}

		Ok(Parsed)
	}
}

use std::path::Path;

use anyhow::{Result, anyhow, bail};

use super::Constants::Manifest_Schema;
use super::Model::Manifest::Struct;
