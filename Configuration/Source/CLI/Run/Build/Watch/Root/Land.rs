//! # CLI::Run::Build::Watch::Root::Land: the Land workspace root
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<PathBuf>`: walks up from the current directory to
//!   the directory holding `pnpm-workspace.yaml` and `Element`.
//! - Refuses when no ancestor is a Land workspace root (mechanism: `Err`).
//!
//! ## Limits
//!
//! - It requires both `pnpm-workspace.yaml` and `Element` in the same
//!   directory.

/// The Land root: the nearest ancestor holding `pnpm-workspace.yaml` and
/// `Element`.
///
/// # Errors
///
/// Returns an error when no ancestor is a Land workspace root.
pub fn Fn() -> anyhow::Result<PathBuf> {

	let mut Dir = std::env::current_dir()?;

	loop {
		if Dir.join("pnpm-workspace.yaml").is_file()

			&& Dir.join("Element").is_dir()

		{
			return Ok(Dir);
		}

		match Dir.parent() {
			Some(Parent) => Dir = Parent.to_path_buf(),

			None => {
				return Err(anyhow::anyhow!(
					"Watch: no Land root (pnpm-workspace.yaml + Element) above {}",

					std::env::current_dir()?.display()
				));
			},
		}
	}
}

use std::path::PathBuf;
