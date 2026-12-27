//! # Bundle::Workbench::Input::Tree_Digest: a deterministic tree digest
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Result<String>`: a deterministic SHA-256 digest of the
//!   compiled tree's files, sorted by file name.
//! - Refuses a walk or read failure as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - It reads every file into memory to hash it.

/// A deterministic digest of the compiled tree's files.
pub(in crate::Bundle::Workbench) fn Fn(Root:&Path) -> Result<String> {
	let mut Hasher = sha2::Sha256::new();

	for Each in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Entry = Each.map_err(|Cause| {
			anyhow!("tree walk {}: {Cause}", Root.display())
		})?;

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		let Relative = Path.strip_prefix(Root).map_err(|Cause| {
			anyhow!("tree relative {}: {Cause}", Path.display())
		})?;

		let Relative = Hosted::Path::Slash::Fn(&Relative.to_string_lossy());

		let Bytes = std::fs::read(Path).map_err(|Cause| {
			anyhow!("tree read {}: {Cause}", Path.display())
		})?;

		Hasher.update(Relative.as_bytes());

		Hasher.update([0u8]);

		Hasher.update(Bytes.as_slice());

		Hasher.update([0u8]);
	}

	let Digest = Hasher.finalize();

	use sha2::Digest as _;

	Ok(hex::encode(&Digest))
}

use std::path::Path;

use anyhow::{Result, anyhow};
