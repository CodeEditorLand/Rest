//! # Fact::Scan::File: the candidate files one pass reads
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Vec<(PathBuf, String)>`: every `.ts` or `.tsx` product file
//!   under `<Root>` as a `(path, relative)` pair, in sorted walk order; a test
//!   (`test`, `tests` or `__tests__` segment, or a `*.test.ts` / `*.test.tsx` /
//!   `*.test.mts` name) is skipped because test fixtures are not product facts.
//! - `MUST` normalise path separators in the relative name to `/` (mechanism:
//!   `replace`).
//! - Refuses a non-TypeScript entry: only `ts` and `tsx` extensions are
//!   candidates (mechanism: `match`/`continue`).
//! - Refuses a walk entry error as a panic: a failed entry is skipped
//!   (mechanism: `Take_Ok_Or` + `continue`).
//!
//! ## Limits
//!
//! - Excludes test fixtures by path segment and file name; a test helper that
//!   does not live under a test directory or carry a `.test.` name is still
//!   selected.
//! - A path that cannot be stripped of `<Root>` yields an empty relative name
//!   rather than a panic (mechanism: `|> Default`).
//!
//! Because: the candidate list is collected before the parallel read/parse so
//! the merge can restore walk order and the coverage counts describe one
//! selection.

use std::path::{Path, PathBuf};

/// Every `.ts` / `.tsx` product file under `Root`, as `(path, relative)` in
/// walk order.
pub fn Fn(Root:&Path) -> Vec<(PathBuf, String)> {
	let mut Paths:Vec<(PathBuf, String)> = Vec::new();

	for Each in walkdir::WalkDir::new(Root).sort_by_file_name() {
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

		if Is_Test(&Relative) {
			continue;
		}

		Paths.push((Path.to_path_buf(), Relative));
	}

	Paths
}

/// Whether a relative path names a test fixture rather than product source.
fn Is_Test(Relative:&str) -> bool {
	let Segments:Vec<&str> = Relative.split('/').collect();

	if Segments
		.iter()
		.any(|Each| matches!(*Each, "test" | "tests" | "__tests__"))
	{
		return true;
	}

	let Name = Segments.last().copied().unwrap_or("");

	Name.ends_with(".test.ts")
		|| Name.ends_with(".test.tsx")
		|| Name.ends_with(".test.mts")
}
