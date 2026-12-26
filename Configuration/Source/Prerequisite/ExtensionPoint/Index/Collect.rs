//! # Prerequisite::ExtensionPoint::Index::Collect: collect TypeScript files
//!
//! ## Contract
//!
//! - `Fn(<Directory>, <Files>)`: collects every `.ts` file below a directory,
//!   excluding `.d.ts` declarations.
//!
//! ## Limits
//!
//! - An unreadable directory contributes nothing.

/// Collect the TypeScript files below a directory.
pub(crate) fn Fn(Directory:&Path, Files:&mut Vec<std::path::PathBuf>) {

	let Entries = R!(Take_Ok_Or(std::fs::read_dir(Directory), Each, _, return));

	for Each in Entries.flatten() {
		let Path = Each.path();

		match Path.is_dir() {
			true => Fn(&Path, Files),

			false => {
				let Name = Path.to_string_lossy();

				if Name.ends_with(".ts") && !Name.ends_with(".d.ts") {
					Files.push(Path);
				}
			},
		}
	}
}

use std::path::Path;
