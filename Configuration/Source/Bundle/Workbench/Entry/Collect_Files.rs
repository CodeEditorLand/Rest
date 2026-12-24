//! # Bundle::Workbench::Entry::Collect_Files: every staged file
//!
//! ## Contract
//!
//! - `Fn(&Path, &str) -> Result<Vec<File>>`: every file in the staging
//!   directory, sorted by path, with its kind, byte length and SHA-256;
//!   `manifest.json` is skipped.
//! - Refuses a walk or read failure as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - It reads every file into memory to hash it.

/// Every file in the staging directory, sorted by path.
pub(in crate::Bundle::Workbench) fn Fn(
	Root:&Path,

	Entry:&str,
) -> Result<Vec<File>> {
	let mut Files:Vec<File> = Vec::new();

	for Each in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Item = Each.map_err(|Cause| {
			anyhow!("bundle walk {}: {Cause}", Root.display())
		})?;

		if !Item.file_type().is_file() {
			continue;
		}

		let Path = Item.path();

		let Relative = Path.strip_prefix(Root).map_err(|Cause| {
			anyhow!("bundle relative {}: {Cause}", Path.display())
		})?;

		let Relative = Relative.to_string_lossy().replace('\\', "/");

		if Relative == "manifest.json" {
			continue;
		}

		let Bytes = std::fs::read(Path).map_err(|Cause| {
			anyhow!("bundle read {}: {Cause}", Path.display())
		})?;

		Files.push(File {
			Path:Relative.clone(),

			Kind:Kind_Of::Fn(&Relative, Entry).to_string(),

			Bytes:Bytes.len() as u64,

			Sha256:Hash_Bytes::Fn(&Bytes),
		});
	}

	Files.sort_by(|A, B| A.Path.cmp(&B.Path));

	Ok(Files)
}

use std::path::Path;

use anyhow::{Result, anyhow};

use crate::Bundle::Manifest::Hash::Bytes as Hash_Bytes;
use crate::Bundle::Manifest::Model::File::Struct as File;

use super::Kind_Of;
