//! # Server::Staging::Copy_Tree: copy one tree to another, creating directories as it goes

/// Copy one tree to another, creating directories as it goes.
///
/// Used only to seed the staging root for an additive (`Clean=false`) build.
///
/// # Errors
///
/// Returns an error when a walk entry cannot be read, or when a directory or
/// file cannot be created or copied.
pub fn Fn(From: &Path, To: &Path) -> anyhow::Result<()> {
	for Each in walkdir::WalkDir::new(From) {
		let Entry = Each?;

		let Target = To.join(Entry.path().strip_prefix(From)?);

		if Entry.file_type().is_dir() {
			std::fs::create_dir_all(&Target)?;
		} else if Entry.file_type().is_file() {
			match Target.parent() {
				Some(Parent) => {
					std::fs::create_dir_all(Parent)?;
				},

				None => {},
			}

			Hosted::File::Writes::CopyChanged::Fn(Entry.path(), &Target).map_err(
				|Why| {
					anyhow::anyhow!(
						"copy {} to {}: {Why}",
						Entry.path().display(),
						Target.display()
					)
				},
			)?;
		}
	}

	Ok(())
}

use std::path::Path;

use anyhow::Context as _;
