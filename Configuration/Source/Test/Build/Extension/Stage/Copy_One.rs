//! # Test::Build::Extension::Stage::Copy_One: copy one file verbatim and return its content row
//!
//! ## Contract
//!
//! - `Fn(Dependency, Target, Relative) -> anyhow::Result<File_Row>`: hashes the source, creates parents and copies through `Hosted::File::Writes::CopyChanged` only when changed.
//!
//! ## Limits
//!
//! - Single file only; no directory recursion.

/// Copy one file verbatim and return its content row.
pub(super) fn Fn(
	Dependency: &Path,

	Target: &Path,

	Relative: &str,
) -> anyhow::Result<File_Row> {
	let From = Dependency.join(Relative);

	let To = Target.join(Relative);

	let (SHA256, Bytes) =
		Hosted::Digest::Stream::Read(&From).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot read {}: {Cause}",
				From.display()
			)
		})?;

	if let Some(Parent) = To.parent() {
		std::fs::create_dir_all(Parent).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot create {}: {Cause}",
				Parent.display()
			)
		})?;
	}

	Hosted::File::Writes::CopyChanged::Fn(&From, &To).map_err(|Why| {
		anyhow::anyhow!(
			"test extension: cannot copy {} -> {}: {Why}",
			From.display(),
			To.display()
		)
	})?;

	Ok(File_Row { Bytes, Path: Relative.to_string(), SHA256 })
}

use std::path::Path;

use super::super::Row::File_Row::Struct as File_Row;
