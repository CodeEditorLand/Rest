//! # Bundle::Manifest::Write: write one manifest
//!
//! ## Contract
//!
//! - `Write(&Path, &Self) -> Result<()>`: writes one manifest as pretty JSON
//!   with a trailing newline through `Hosted::File::Writes::WriteChanged` (atomic,
//!   missing parents created, identical bytes skipped).
//! - Refuses a serialise or write failure as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - Nothing at this level: the shared file owner decides parent creation and
//!   replacement policy.

impl ModelManifest {
	/// Write one manifest as pretty JSON with a trailing newline.
	pub fn Write(At: &Path, Manifest: &Self) -> Result<()> {
		let Text = serde_json::to_string_pretty(Manifest)
			.map_err(|Each| anyhow!("manifest serialise: {Each}"))?;

		Hosted::File::Writes::WriteChanged::Fn(At, &format!("{Text}\n")).map_err(
			|Each| anyhow!("manifest write {}: {Each}", At.display()),
		)?;

		let _ = Hosted::Scan::Cache::Invalidate_Any(At);

		Ok(())
	}
}

use std::path::Path;

use anyhow::{Result, anyhow};

use super::Model::Manifest::ModelManifest;
