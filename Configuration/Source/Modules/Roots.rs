//! # Modules::Roots: the node_modules directories up the path

/// The `node_modules` directories on the path from the working directory to
/// the filesystem root that exist.
pub(super) fn Fn() -> Vec<PathBuf> {

	let mut Roots:Vec<PathBuf> = Vec::new();

	let mut Cursor = std::env::current_dir().ok();

	while let Some(Directory) = Cursor {
		let NodeModules = Directory.join("node_modules");

		if NodeModules.is_dir() {
			Roots.push(NodeModules);
		}

		Cursor = Directory.parent().map(|Each| Each.to_path_buf());
	}

	Roots
}

use std::path::PathBuf;
