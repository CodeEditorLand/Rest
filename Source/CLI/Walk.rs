//! # CLI::Walk: every file below the root
//!
//! ## What this is
//!
//! The one directory walk: every file below the root, minus the paths whose
//! text carries an excluded fragment, each split into its components.
//!
//! ## Why it exists
//!
//! Two builders read the same list, so the list is produced once and handed
//! to them. The exclusion is a plain substring test, which is what the
//! `--Exclude` help has always promised.
//!
//! ## What it refuses
//!
//! - An error on one unreadable directory: a walk that stops at the first
//!   permission failure builds nothing, so an entry that cannot be read is
//!   skipped instead.
//! - A second traversal: the result is the walk's only output.

use walkdir::WalkDir;

use crate::CLI::Options;

/// Every file below the root whose path carries no excluded fragment.
pub fn Fn(Options:&Options::Struct) -> Vec<Vec<String>> {
	WalkDir::new(&Options.Root)
		.follow_links(true)
		.into_iter()
		.filter_map(|Each| {
			let Path = Each.ok()?.path().display().to_string();

			match Options
				.Exclude
				.iter()
				.any(|Exclude| !Exclude.is_empty() && Path.contains(Exclude))
			{
				true => None,

				false => {
					Some(
						Path.split(Options.Separator)
							.map(|One| One.to_string())
							.collect(),
					)
				},
			}
		})
		.collect()
}
