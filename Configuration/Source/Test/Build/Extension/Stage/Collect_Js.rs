//! # Test::Build::Extension::Stage::Collect_Js: collect every .js file below Directory, skipping node_modules
//!
//! ## Contract
//!
//! - `Fn(Directory, Files) -> anyhow::Result<()>`: recursively appends every `.js` file below Directory to Files and skips `node_modules`.
//!
//! ## Limits
//!
//! - A missing directory is an empty result; no symlink handling.

/// Collect every `.js` file below `Directory`, skipping `node_modules`.
pub(in crate::Test::Build::Extension) fn Fn(
	Directory: &Path,

	Files: &mut Vec<PathBuf>,
) -> anyhow::Result<()> {
	if !Directory.is_dir() {
		return Ok(());
	}

	for Entry in std::fs::read_dir(Directory).map_err(|Cause| {
		anyhow::anyhow!(
			"test extension: cannot read {}: {Cause}",
			Directory.display()
		)
	})? {
		let Path = Entry
			.map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: cannot read entry in {}: {Cause}",
					Directory.display()
				)
			})?
			.path();

		if Path.is_dir() {
			if Path.file_name().and_then(|Each| Each.to_str())
				== Some("node_modules")
			{
				continue;
			}

			Collect_Js(&Path, Files)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("js")
		{
			Files.push(Path);
		}
	}

	Ok(())
}

use std::path::{Path, PathBuf};
