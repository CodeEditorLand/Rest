//! # Fact::Scan::File::Fn: the candidate files one pass reads
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Vec<(PathBuf, String)>`: every `.ts` or `.tsx` product file
//!   under `<Root>` as a `(path, relative)` pair, in sorted walk order; a test
//!   fixture is skipped because test fixtures are not product facts.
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
			.map(|Each| Hosted::Path::Slash::Fn(&Each.to_string_lossy()))
			|> Default);

		if Is_Test::Fn(&Relative) {
			continue;
		}

		Paths.push((Path.to_path_buf(), Relative));
	}

	Paths
}

use std::path::{Path, PathBuf};

use super::Is_Test;
