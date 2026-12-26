//! # Bundle::Manifest::Verify: verify a manifest's files
//!
//! ## Contract
//!
//! - `Verify(&self, Dir) -> Result<()>`: verifies the schema, that the entry
//!   exists, that every declared file exists and matches its length and hash,
//!   and that every additive asset row names a consistently declared file and a
//!   tree-relative source.
//! - Refuses an unknown schema, a missing entry or file, a non-relative path, a
//!   length mismatch or a digest mismatch as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - It checks only the files listed in the manifest.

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

			if Digest != Each.SHA256 {
				bail!(
					"manifest file {} digest {} != {}",
					Each.Path,
					Digest,
					Each.SHA256
				);
			}
		}

		for Asset in &self.Assets {
			if Asset.Source.is_empty()
				|| Asset.Source.contains('\\')
				|| Path::new(&Asset.Source).is_absolute()
				|| Asset
					.Source
					.split('/')
					.any(|Part| Part.is_empty() || Part == "." || Part == "..")
			{
				bail!(
					"manifest asset source `{}` is not tree-relative",
					Asset.Source
				);
			}

			let Declared =
				self.Files.iter().find(|Each| Each.Path == Asset.Path);

			match Declared {
				Some(File)
					if File.Bytes == Asset.Bytes
						&& File.SHA256 == Asset.SHA256
						&& File.Kind == Asset.Kind => {},

				_ => {
					bail!(
						"manifest asset `{}` is not declared consistently in \
						 files",
						Asset.Path
					);
				},
			}
		}

		Ok(())
	}
}

use std::path::Path;

use anyhow::{Result, anyhow, bail};

use super::{
	Constants::Manifest_Schema,
	Hash::Bytes as Hash_Bytes,
	Model::Manifest::Struct,
};
