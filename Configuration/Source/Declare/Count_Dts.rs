//! # Declare::Count_Dts: count the `.d.ts` files below a directory

/// Count the `.d.ts` files below a directory.
pub(super) fn Fn(Root:&Path) -> usize {

	let mut Total = 0usize;

	let mut Stack:Vec<PathBuf> = vec![Root.to_path_buf()];

	while let Some(Dir) = Stack.pop() {
		let Ok(Entries) = std::fs::read_dir(&Dir) else {
			continue;
		};

		for Each in Entries.flatten() {
			let Path = Each.path();

			if Path.is_dir() {
				Stack.push(Path);
			} else if Path
				.file_name()
				.and_then(|Each| Each.to_str())
				.map(|Each| Each.ends_with(".d.ts"))
				.unwrap_or(false)

			{
				Total += 1;
			}
		}
	}

	Total
}

use std::path::{Path, PathBuf};
