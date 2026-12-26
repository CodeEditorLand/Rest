//! # Fact::Upstream::TauriConfig::Resolve: a config path resolved against the current directory
//!
//! ## Contract
//!
//! - `Fn(<Config>) -> Result<PathBuf, String>`: returns `<Config>` unchanged
//!   when it is absolute, else joins it onto the current directory.
//! - Refuses an unreadable current directory as `Err` with the cause
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not canonicalise the path or check that the file exists.

/// Resolve a relative config path against the current directory.
pub fn Fn(Config:&Path) -> Result<PathBuf, String> {

	if Config.is_absolute() {
		return Ok(Config.to_path_buf());
	}

	std::env::current_dir()
		.map(|Dir| Dir.join(Config))
		.map_err(|Cause| format!("tauri config cwd: {Cause}"))
}

use std::path::{Path, PathBuf};
