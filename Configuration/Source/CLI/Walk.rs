//! # CLI::Walk: every path below the root
//!
//! ## Contract
//!
//! - `Fn(&Options::Struct) -> Vec<Vec<String>>`: walks `Root` recursively
//!   following links, skips unreadable entries whose slash-normalised path
//!   contains any non-empty `Exclude` fragment, and splits each remaining path
//!   on `Separator` into owned components.
//! - Refuses an unreadable entry: a walk error is skipped rather than aborting
//!   the walk (mechanism: `Each.ok()?`).
//! - Refuses an excluded path: a fragment is a plain substring test on the
//!   slash-normalised displayed path (mechanism: `Normalised.contains(Exclude)`).
//!
//! ## Limits
//!
//! - It yields directory entries as well as files; it does not filter by
//!   `Pattern`.
//! - It follows symlinks and does not canonicalize paths.

use walkdir::WalkDir;

use crate::CLI::Options;

/// Every path below the root whose displayed path carries no excluded
/// fragment, split into its components.
pub fn Fn(Options:&Options::Struct) -> Vec<Vec<String>> {
	WalkDir::new(&Options.Root)
		.follow_links(true)
		.into_iter()
		.filter_map(|Each| {
			let Path = Each.ok()?.path().display().to_string();

			let Normalised = Path.replace('\\', "/");

			match Options
				.Exclude
				.iter()
				.any(|Exclude| !Exclude.is_empty() && Normalised.contains(Exclude))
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
