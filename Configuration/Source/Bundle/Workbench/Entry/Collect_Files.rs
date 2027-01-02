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
//! - It walks the staging tree through the shared `Hosted::Scan::Files` walker
//!   and digests each file through `Hosted::Scan::File::Digest`
//!   (stamp-validated shared cache; streaming bounded chunks on a miss).

/// Every file in the staging directory, sorted by path.
pub(in crate::Bundle::Workbench) fn Fn(
	Root: &Path,

	Entry: &str,
) -> Result<Vec<File>> {
	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: &[],

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: false,

		Refuse_Errors: true,
	};

	let Paths = Hosted::Scan::Files::Try(Root, &Options)
		.map_err(|Cause| anyhow!("bundle walk {}: {Cause}", Root.display()))?;

	let mut Files: Vec<File> = Vec::new();

	for Path in Paths {
		let Relative = Path.strip_prefix(Root).map_err(|Cause| {
			anyhow!("bundle relative {}: {Cause}", Path.display())
		})?;

		let Relative = Spatial::Path::Slash::Fn(&Relative.to_string_lossy());

		if Relative == "manifest.json" {
			continue;
		}

		let (SHA256, Bytes) =
			Hosted::Scan::File::Digest(&Path).map_err(|Cause| {
				anyhow!("bundle read {}: {Cause}", Path.display())
			})?;

		Files.push(File {
			Path: Relative.clone(),

			Kind: Kind_Of::Fn(&Relative, Entry).to_string(),

			Bytes,

			SHA256,
		});
	}

	Files.sort_by(|A, B| A.Path.cmp(&B.Path));

	Ok(Files)
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn collect_files_streams_large_multi_chunk_file() {
		let Root = std::env::temp_dir()
			.join(format!("land-rest-collect-files-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch");

		let Bytes: Vec<u8> = (0..(3 * 64 * 1024 + 123))
			.map(|Index| (Index % 251) as u8)
			.collect();

		std::fs::write(Root.join("large.js"), &Bytes).expect("large file");

		std::fs::write(Root.join("manifest.json"), b"{}").expect("manifest");

		let Files = Fn(&Root, "Main").expect("collect files");

		assert_eq!(Files.len(), 1);

		assert_eq!(Files[0].Path, "large.js");

		assert_eq!(Files[0].Bytes, Bytes.len() as u64);

		assert_eq!(Files[0].SHA256, Hosted::Digest::Bytes::Fn(&Bytes));

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::path::Path;

use anyhow::{Result, anyhow};
use Common::Bundle::Manifest::Model::File::ModelFile as File;

use super::Kind_Of;
