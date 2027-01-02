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
	let Start = std::env::current_dir()?;

	match Hosted::Workspace::Root::Walk_Where(&Start, &|Dir| {
		Hosted::Workspace::Root::Has_Marker(Dir) && Dir.join("Element").is_dir()
	}) {
		Some(Root) => Ok(Root),

		None => Err(anyhow::anyhow!(
			"Watch: no Land root (pnpm-workspace.yaml + Element) above {}",
			Start.display()
		)),
	}
}

use std::path::PathBuf;
