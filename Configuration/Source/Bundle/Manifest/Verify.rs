//! # Bundle::Manifest::Verify: verify a manifest's files
//!
//! ## Contract
//!
//! - `Verify(&self, Dir) -> Result<()>`: verifies the schema, that the entry
//!   exists, and that every declared file exists and matches its length and
//!   hash.
//! - Refuses an unknown schema, a missing entry or file, a non-relative path,
//!   a length mismatch or a digest mismatch as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - It checks only the files listed in the manifest.

use std::path::Path;

use anyhow::{Result, anyhow, bail};

use super::Constants::Manifest_Schema;
use super::Hash::Bytes as Hash_Bytes;
use super::Model::Manifest::Struct;

impl Struct {
	/// Verify every declared file exists and matches its length and hash.
	pub fn Verify(&self, Dir:&Path) -> Result<()> {
		if self.Schema != Manifest_Schema::Const {
			bail!(
				"manifest schema `{}` is not `{}`",
				self.Schema,
				Manifest_Schema::Const
			);
		}

		let Entry = Dir.join(&self.Entry);

		if !Entry.is_file() {
			bail!("manifest entry `{}` is missing", Entry.display());
		}

		for Each in &self.Files {
			if Each.Path.is_empty()
				|| Path::new(&Each.Path).is_absolute()
				|| Each.Path.split('/').any(|Part| Part == "..")
			{
				bail!(
					"manifest file path `{}` is not bundle-relative",
					Each.Path
				);
			}

			let At = Dir.join(&Each.Path);

			let Bytes = std::fs::read(&At).map_err(|Cause| {
				anyhow!("manifest file {}: {Cause}", At.display())
			})?;

			if Bytes.len() as u64 != Each.Bytes {
				bail!(
					"manifest file {} is {} bytes, expected {}",
					Each.Path,
					Bytes.len(),
					Each.Bytes
				);
			}

			let Digest = Hash_Bytes::Fn(&Bytes);

			if Digest != Each.Sha256 {
				bail!(
					"manifest file {} digest {} != {}",
					Each.Path,
					Digest,
					Each.Sha256
				);
			}
		}

		Ok(())
	}
}
