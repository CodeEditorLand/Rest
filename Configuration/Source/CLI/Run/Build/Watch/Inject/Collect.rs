//! # CLI::Run::Build::Watch::Inject::Collect: walk a directory for HTML files
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <Out>)`: walks `Dir` for `.html` files, skipping build-owned
//!   asset directories (`Static`, `node_modules`, `_astro`, `Favicon`,
//!   `Isolation`).
//!
//! ## Limits
//!
//! - An unreadable directory contributes nothing.

/// Walk `Dir` for HTML files, skipping build-owned asset directories.
pub(super) fn Fn(Dir:&Path, Out:&mut Vec<PathBuf>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		if Path.is_dir() {
			if matches!(
				Each.file_name().to_str(),

				Some(
					"Static"
						| "node_modules"
						| "_astro"
						| "Favicon"
						| "Isolation"
				)
			) {
				continue;
			}

			Fn(&Path, Out);

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) == Some("html") {
			Out.push(Path);
		}
	}
}

use std::path::{Path, PathBuf};
