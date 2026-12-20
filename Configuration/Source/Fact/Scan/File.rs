//! # Fact::Scan::File: the candidate files one pass reads
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Vec<(PathBuf, String)>`: every `.ts` or `.tsx` file under
//!   `<Root>` as a `(path, relative)` pair, in walk order.
//! - `MUST` normalise path separators in the relative name to `/` (mechanism:
//!   `replace`).
//! - Refuses a non-TypeScript entry: only `ts` and `tsx` extensions are
//!   candidates (mechanism: `match`/`continue`).
//! - Refuses a walk entry error as a panic: a failed entry is skipped
//!   (mechanism: `Take_Ok_Or` + `continue`).
//!
//! ## Limits
//!
//! - Does not exclude test fixtures: the whole source tree is selected, tests
//!   included.
//! - A path that cannot be stripped of `<Root>` yields an empty relative name
//!   rather than a panic (mechanism: `|> Default`).
//!
//! Because: the candidate list is collected before the parallel read/parse so
//! the merge can restore walk order and the coverage counts describe one
//! selection.

use std::path::{Path, PathBuf};

/// Every `.ts` / `.tsx` file under `Root`, as `(path, relative)` in walk
/// order.
pub fn Fn(Root:&Path) -> Vec<(PathBuf, String)> {

	let mut Paths:Vec<(PathBuf, String)> = Vec::new();

	for Each in walkdir::WalkDir::new(Root) {
		let Entry = R!(Take_Ok_Or(Each, Each, _, continue));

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
