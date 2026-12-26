//! # Fact::Upstream::LifecyclePhase::Resolve: a source path resolved against the current directory
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> Result<PathBuf, String>`: returns `<Source>` unchanged
//!   when it is absolute, else joins it onto the current directory.
//! - Refuses an unreadable current directory as `Err` with the cause
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not canonicalise the path or check that the file exists.

/// Resolve a relative source path against the current directory.
pub fn Fn(Source:&Path) -> Result<PathBuf, String> {

	if Source.is_absolute() {
		return Ok(Source.to_path_buf());
	}

	std::env::current_dir()
		.map(|Dir| Dir.join(Source))
		.map_err(|Cause| format!("lifecycle phase cwd: {Cause}"))
}

use std::path::{Path, PathBuf};
