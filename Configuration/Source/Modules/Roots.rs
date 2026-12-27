//! # Modules::Roots: the node_modules directories up the path
//!
//! ## Contract
//!
//! - `Fn() -> Vec<PathBuf>`: the existing `node_modules` directories on the
//!   path from the working directory to the filesystem root.
//! - `From(&Path) -> Vec<PathBuf>`: the same walk starting at `Start`, used by
//!   callers that resolve from an extension directory as well as the working
//!   directory.
//!
//! ## Limits
//!
//! - Only directories that already exist are returned; nothing is created.

/// The `node_modules` directories on the path from the working directory to
/// the filesystem root that exist.
pub(crate) fn Fn() -> Vec<PathBuf> {

	let Cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::new());

	From(&Cwd)
}

/// The existing `node_modules` directories on the path from `Start` to the
/// filesystem root.
pub(crate) fn From(Start:&Path) -> Vec<PathBuf> {

	let mut Roots:Vec<PathBuf> = Vec::new();

	let mut Cursor = match Start.as_os_str().is_empty() {
		true => None,

		false => Some(Start),
	};

	while let Some(Directory) = Cursor {

		let NodeModules = Directory.join("node_modules");

		if NodeModules.is_dir() {
			Roots.push(NodeModules);
		}

		Cursor = Directory.parent();
	}

	Roots
}

use std::path::{Path, PathBuf};
