//! # Facts::Scan::Files: the candidate files one pass reads
//!
//! ## What this is
//!
//! Walks the pinned source root and returns every `.ts` / `.tsx` file as a
//! `(path, relative)` pair, in walk order.
//!
//! ## Why it exists
//!
//! The candidate list is collected before the parallel read/parse so the merge
//! can restore walk order and the coverage counts describe one selection.
//!
//! ## What it refuses
//!
//! - A non-TypeScript file: only `ts` and `tsx` extensions are candidates.
//! - A path outside the root: the relative name defaults to empty (`|>
//!   Default`), never a panic; separators are normalised to `/`.
//! - A test fixture exclusion: the whole source is mined, tests included - a
//!   test fixture calls the same declaration surfaces and the review ranks what
//!   matters.

use std::path::{Path, PathBuf};

/// Every `.ts` / `.tsx` file under `Root`, as `(path, relative)` in walk
/// order.
pub fn Fn(Root:&Path) -> Vec<(PathBuf, String)> {
	let mut Paths:Vec<(PathBuf, String)> = Vec::new();

	for Each in walkdir::WalkDir::new(Root) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		let Extension = crate::Classify::Extension::Fn(Path);

		if Extension != Some("ts") && Extension != Some("tsx") {
			continue;
		}

		let Relative = R!(Path
			.strip_prefix(Root)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			|> Default);

		Paths.push((Path.to_path_buf(), Relative));
	}

	Paths
}
