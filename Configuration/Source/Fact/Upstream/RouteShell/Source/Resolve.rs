//! # Fact::Upstream::RouteShell::Resolve: a Sky path resolved against the current directory
//!
//! ## Contract
//!
//! - `Fn(<Sky>) -> Result<PathBuf, String>`: returns `<Sky>` unchanged when it
//!   is absolute, else joins it onto the current directory.
//! - Refuses an unreadable current directory as `Err` with the cause
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not canonicalise the path or check that the file exists.

/// Resolve a relative Sky path against the current directory.
pub fn Fn(Sky:&Path) -> Result<PathBuf, String> {

	if Sky.is_absolute() {
		return Ok(Sky.to_path_buf());
	}

	std::env::current_dir()
		.map(|Dir| Dir.join(Sky))
		.map_err(|Cause| format!("route shell cwd: {Cause}"))
}

use std::path::{Path, PathBuf};
