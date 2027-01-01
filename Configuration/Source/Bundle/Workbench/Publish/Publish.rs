//! # Bundle::Workbench::Publish::Publish: publish the staging directory
//!
//! ## Contract
//!
//! - `Fn(&Path, &Path) -> Result<()>`: publishes the staging directory as
//!   `Out`, replacing an existing tree only after the new one is complete.
//! - Refuses a rename failure as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - A failure to remove the previous tree is warned, not returned.

/// Publish the staging directory as `Out`, replacing an existing tree only
/// after the new one is complete.
pub(in crate::Bundle::Workbench) fn Fn(
	Staging: &Path,

	Out: &Path,
) -> Result<()> {
	let Parent = Out
		.parent()
		.map(Path::to_path_buf)
		.unwrap_or_else(|| PathBuf::from("."));

	let Name =
		Out.file_name().and_then(|Each| Each.to_str()).unwrap_or("bundle");

	let Previous =
		Parent.join(format!(".{Name}.previous-{}", std::process::id()));

	if Out.exists() {
		if Previous.exists() {
			Remove_Path::Fn(&Previous).map_err(|Each| {
				anyhow!("previous clear {}: {Each}", Previous.display())
			})?;
		}

		std::fs::rename(Out, &Previous)
			.map_err(|Each| anyhow!("move {} aside: {Each}", Out.display()))?;

		match std::fs::rename(Staging, Out) {
			Ok(()) => {
				if let Err(Cause) = Remove_Path::Fn(&Previous) {
					Hosted::BestEffort_Stderr!(
						"warn: previous bundle {} not removed: {Cause}\n",
						Previous.display(),
					);
				}
			},

			Err(Cause) => {
				return Err(match std::fs::rename(&Previous, Out) {
					Ok(()) => anyhow!("publish {}: {Cause}", Out.display()),

					Err(Rollback) => {
						anyhow!(
							"publish {}: {Cause}; restoring previous {} failed: \
						 {Rollback}",
							Out.display(),
							Previous.display()
						)
					},
				});
			},
		}
	} else {
		std::fs::rename(Staging, Out)
			.map_err(|Each| anyhow!("publish {}: {Each}", Out.display()))?;
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};

use super::Remove_Path;
