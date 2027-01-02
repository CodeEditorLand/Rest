//! # Server::Staging::Recover: put the previous tree back when a swap was interrupted between its two renames

/// Put the previous tree back when a swap was interrupted between its two
/// renames.
///
/// A no-op when `Final` exists or `Previous` does not, so it is safe to call at
/// the start of every build.
///
/// # Errors
///
/// Returns an error when the rename fails.
pub fn Fn(Final: &str, Previous: &str) -> anyhow::Result<()> {
	if !Path::new(Final).exists() && Path::new(Previous).exists() {
		std::fs::rename(Previous, Final)?;
	}

	Ok(())
}

use std::path::Path;

use anyhow::Context as _;
