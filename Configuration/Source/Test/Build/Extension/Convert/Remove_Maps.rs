//! # Test::Build::Extension::Convert::Remove_Maps: remove stale OXC source maps below a converted output root
//!
//! ## Contract
//!
//! - `Fn(Root) -> anyhow::Result<()>`: removes every `.js.map` file below Root in sorted walk order.
//!
//! ## Limits
//!
//! - A missing root is a no-op; only `.js.map` files are removed.

/// Remove stale OXC source maps below a converted output root.
pub(in crate::Test::Build::Extension) fn Fn(Root: &Path) -> anyhow::Result<()> {
	if !Root.is_dir() {
		return Ok(());
	}

	for Entry in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Entry = Entry.map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot walk {}: {Cause}",
				Root.display()
			)
		})?;

		if Entry.file_type().is_file()
			&& Entry.path().to_string_lossy().ends_with(".js.map")
		{
			std::fs::remove_file(Entry.path()).map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: cannot remove stale map {}: {Cause}",
					Entry.path().display()
				)
			})?;
		}
	}

	Ok(())
}

use std::path::Path;
