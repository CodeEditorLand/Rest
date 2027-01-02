//! # CLI::Path::Walk: every path below the root
//!
//! ## Contract
//!
//! - `Fn(&Options::PathOptionsRow) -> Vec<Vec<String>>`: walks `Root`
//!   recursively following links, keeps only files, skips unreadable entries
//!   whose slash-normalised path contains any non-empty `Exclude` fragment, and
//!   splits each remaining path on `Separator` into owned components.
//! - Refuses an unreadable entry: a walk error is skipped rather than aborting
//!   the walk (mechanism: `Each.ok()?`).
//! - Refuses an excluded path: a fragment is a plain substring test on the
//!   slash-normalised displayed path (mechanism:
//!   `Normalised.contains(Exclude)`).
//!
//! ## Limits
//!
//! - It does not filter by `Pattern`; the builders match the pattern.
//! - It follows symlinks and does not canonicalize paths.

/// Every path below the root whose displayed path carries no excluded
/// fragment, split into its components.
pub fn Fn(Options: &Options::PathOptionsRow) -> Vec<Vec<String>> {
	WalkDir::new(&Options.Root)
		.follow_links(true)
		.into_iter()
		.filter_map(|Each| {
			let Entry = Each.ok()?;

			if !Entry.file_type().is_file() {
				return None;
			}

			let Path = Entry.path().display().to_string();

			let Normalised = Spatial::Path::Slash::Fn(&Path);

			match Options.Exclude.iter().any(|Exclude| {
				!Exclude.is_empty() && Normalised.contains(Exclude)
			}) {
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

use walkdir::WalkDir;

use crate::CLI::Path::Options;
