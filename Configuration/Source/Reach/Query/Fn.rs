//! # Reach::Query::Fn: report how much of the tree the entries reach

/// Report how much of the tree the entries reach.
pub fn Fn(Paths: &Layout::RestLayoutRow, Entries: &[&str]) -> Result<()> {
	let Base = Path::new(Paths.Target).join(Paths.Out);

	let (Seen, Unresolved) = Reachable(&Base, Entries);

	let mut Total: usize = 0;

	let mut TotalBytes: u64 = 0;

	let mut ReachedBytes: u64 = 0;

	let mut Reached: usize = 0;

	let Files: Vec<PathBuf> = walkdir::WalkDir::new(&Base)
		.into_iter()
		.filter_map(|Each| Each.ok())
		.filter(|Entry| {
			Entry.file_type().is_file()
				&& crate::Classify::Extension::Fn(Entry.path()) == Some("js")
		})
		.map(|Entry| Entry.path().to_path_buf())
		.collect();

	// One metadata stat per file, so the count runs on the pool and the
	// totals are folded in file order.
	let Counted: Vec<(bool, u64)> = Files
		.par_iter()
		.map(|Path: &PathBuf| -> (bool, u64) {
			let Bytes =
				std::fs::metadata(Path).map(|Each| Each.len()).unwrap_or(0);

			(Seen.contains(Path), Bytes)
		})
		.collect();

	for (ReachedOne, Bytes) in Counted {
		Total += 1;

		TotalBytes += Bytes;

		if ReachedOne {
			Reached += 1;

			ReachedBytes += Bytes;
		}
	}

	println!(
		"reach\t{}/{} modules, {:.1}/{:.1} MB reachable, {} relative \
		 specifier(s) unresolved",
		Reached,
		Total,
		ReachedBytes as f64 / 1_048_576.0,
		TotalBytes as f64 / 1_048_576.0,
		Unresolved
	);

	Ok(())
}

use std::path::{Path, PathBuf};

use anyhow::Result;
use rayon::prelude::*;

use crate::Layout;
use super::Reachable::Fn as Reachable;
