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
//! - It reads every file into memory to hash it; the incremental hash itself is
//!   `Hosted::Digest::Stream::Struct`, so this file owns only the tree framing
//!   (relative path, NUL, bytes, NUL).

/// A deterministic digest of the compiled tree's files.
pub(in crate::Bundle::Workbench) fn Fn(Root:&Path) -> Result<String> {

	let mut Hasher = Hosted::Digest::Stream::Struct::New();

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

		Hasher.Update(Relative.as_bytes());

		Hasher.Update(&[0u8]);

		Hasher.Update(Bytes.as_slice());

		Hasher.Update(&[0u8]);
	}

	Ok(Hasher.Finish())
}

use std::path::Path;

use anyhow::{Result, anyhow};
