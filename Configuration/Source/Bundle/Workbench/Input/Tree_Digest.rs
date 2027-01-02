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
//! - Each file is streamed into the incremental
//!   `Hosted::Digest::Stream::DigestStream` through
//!   `Hosted::Digest::Stream::Read_Into` in bounded chunks, so no file is read
//!   whole; this file owns only the tree framing (relative path, NUL, bytes,
//!   NUL).

/// A deterministic digest of the compiled tree's files.
pub(in crate::Bundle::Workbench) fn Fn(Root: &Path) -> Result<String> {
	let mut Hasher = Hosted::Digest::Stream::DigestStream::New();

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

		let Relative = Spatial::Path::Slash::Fn(&Relative.to_string_lossy());

		Hasher.Update(Relative.as_bytes());

		Hasher.Update(&[0u8]);

		Hosted::Digest::Stream::Read_Into(Path, &mut Hasher).map_err(
			|Cause| anyhow!("tree read {}: {Cause}", Path.display()),
		)?;

		Hasher.Update(&[0u8]);
	}

	Ok(Hasher.Finish())
}

use std::path::Path;

use anyhow::{Result, anyhow};
