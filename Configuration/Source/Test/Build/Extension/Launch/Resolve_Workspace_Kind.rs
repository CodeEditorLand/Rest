//! # Test::Build::Extension::Launch::Resolve_Workspace_Kind: the workspace kind a suite opens
//!
//! ## Contract
//!
//! - `Fn(&Suite) -> &'static str`: `workspace` for a `.code-workspace` fixture, `folder` for a directory and `temporary` for a missing workspace.
//!
//! ## Limits
//!
//! - Pure classification; no filesystem access.

/// The workspace a suite opens, derived from its upstream fixture: `folder`
/// for a plain directory, `workspace` for a `.code-workspace` file and
/// `temporary` when the upstream script opens a fresh `mktemp -d` folder.
pub fn Fn(Suite: &Suite) -> &'static str {
	match Suite.Workspace {
		Some(Path) if Path.ends_with(".code-workspace") => "workspace",

		Some(_) => "folder",

		None => "temporary",
	}
}

use super::super::Catalog::Suite::Struct as Suite;
