//! # Test::Build::Extension::Stage::Copy_Js: copy every .js file from Directory below Root to Destination
//!
//! ## Contract
//!
//! - `Fn(Root, Directory, Destination) -> anyhow::Result<usize>`: copies every changed `.js` file below Directory into Destination at the same relative path and returns the count.
//!
//! ## Limits
//!
//! - Only `.js` files; stale destination files are not removed.

/// Copy every `.js` file from `Directory` below `Root` to `Destination`.
pub(in crate::Test::Build::Extension) fn Fn(
	Root: &Path,

	Directory: &Path,

	Destination: &Path,
) -> anyhow::Result<usize> {
	let mut Count = 0usize;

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
			Count += Copy_Js(Root, &Path, Destination)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("js")
		{
			let Target =
				Destination.join(Path.strip_prefix(Root).map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: relative path {}: {Cause}",
						Path.display()
					)
				})?);

			if let Some(Parent) = Target.parent() {
				std::fs::create_dir_all(Parent).map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: cannot create {}: {Cause}",
						Parent.display()
					)
				})?;
			}

			Hosted::File::Writes::CopyChanged::Fn(&Path, &Target).map_err(|Why| {
				anyhow::anyhow!(
					"test extension: cannot copy {} -> {}: {Why}",
					Path.display(),
					Target.display()
				)
			})?;

			Count += 1;
		}
	}

	Ok(Count)
}

use std::path::Path;
