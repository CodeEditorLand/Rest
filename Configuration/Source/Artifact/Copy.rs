//! # Artifact::Copy: one file or one tree copied to its destination
//!
//! ## What this is
//!
//! The copy step: `One` copies a file (skipping when the destination already
//! matches by size and time, `Conflict` when it differs and `Force` is false),
//! `Tree` walks a source tree, honours the candidate's declared exclusions,
//! creates the directories and copies the files on rayon's pool, folding the
//! results in walk order.
//!
//! ## Why it exists
//!
//! `Artifact::Fn` decides which candidate to realise; the copy itself is one
//! step value (`Step`) so the single-file and tree cases report the same
//! outcomes, and a tree's parallel copies report the same first conflict or
//! refusal a sequential pass would have.
//!
//! ## What it refuses
//!
//! - A destination that differs and may not be overwritten: `Conflict`, not
//!   `Unchanged`.
//! - An I/O failure: `Refused` with the cause, never "the source was absent".
//! - A declared exclusion: skipped per entry (every entry below an excluded
//!   directory carries the pattern in its own relative path, so the subtree is
//!   pruned without a second walk).
//!
//! Implementation detail: freshness by size and time (`NeedsCopy`) is a fast
//! path, not proof of content identity.

use std::path::Path;

use rayon::prelude::*;

/// What one copy step did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
	Published,

	Unchanged,

	Conflict,

	Refused(String),
}

/// Whether a destination needs the copy: absent, a different size, or older.
///
/// Directories always need it, so a walk descends into them.
pub fn NeedsCopy(Source:&Path, Destination:&Path) -> bool {
	let SourceStat = match std::fs::metadata(Source) {
		Ok(Each) => Each,

		Err(_) => {
			return true;
		},
	};

	match SourceStat.is_dir() {
		true => {
			return true;
		},

		false => {},
	}

	let DestinationStat = match std::fs::metadata(Destination) {
		Ok(Each) => Each,

		Err(_) => {
			return true;
		},
	};

	match DestinationStat.len() != SourceStat.len() {
		true => {
			return true;
		},

		false => {},
	}

	match (DestinationStat.modified(), SourceStat.modified()) {
		(Ok(Destination), Ok(Source)) => Destination < Source,

		_ => true,
	}
}

/// Copy one file.
pub fn One(Source:&Path, Destination:&Path, Force:bool) -> Step {
	match Destination.parent() {
		Some(Parent) => {
			match std::fs::create_dir_all(Parent) {
				Ok(_) => {},

				Err(Cause) => {
					return Step::Refused(Cause.to_string());
				},
			}
		},

		None => {},
	}

	match NeedsCopy(Source, Destination) {
		false => {
			return Step::Unchanged;
		},

		true => {},
	}

	match !Force && Destination.exists() {
		true => {
			return Step::Conflict;
		},

		false => {},
	}

	match std::fs::copy(Source, Destination) {
		Ok(_) => Step::Published,

		Err(Cause) => Step::Refused(Cause.to_string()),
	}
}

/// Whether a relative path carries a declared exclusion.
fn Excluded(Relative:&Path, Patterns:&[String]) -> bool {
	let Text = Relative.to_string_lossy();

	Patterns.iter().any(|Each| !Each.is_empty() && Text.contains(Each.as_str()))
}

/// Copy one tree, skipping entries the destination already matches.
pub fn Tree(
	Source:&Path,

	Destination:&Path,

	Force:bool,

	Exclude:&[String],
) -> Step {
	let mut Dirs:Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::new();

	let mut Files:Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::new();

	for Each in walkdir::WalkDir::new(Source) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(Cause) => {
				return Step::Refused(Cause.to_string());
			},
		};

		let Relative = match Entry.path().strip_prefix(Source) {
			Ok(Each) => Each,

			Err(Cause) => {
				return Step::Refused(Cause.to_string());
			},
		};

		let Target = Destination.join(Relative);

		// A declared exclusion keeps the decision in the config: test suites, a
		// bundled agent, perf fixtures. Every entry below an excluded
		// directory carries the pattern in its own relative path, so skipping
		// per entry prunes the subtree without a second walk.
		if Excluded(Relative, Exclude) {
			continue;
		}

		match Entry.file_type().is_dir() {
			true => {
				Dirs.push((Entry.path().to_path_buf(), Target));
			},

			false => {
				Files.push((Entry.path().to_path_buf(), Target));
			},
		}
	}

	for (_, Target) in &Dirs {
		match std::fs::create_dir_all(Target) {
			Ok(_) => {},

			Err(Cause) => {
				return Step::Refused(Cause.to_string());
			},
		}
	}

	// Every file is its own copy decision, so the copies run on rayon's pool;
	// the results are folded in walk order, so the first conflict or refusal
	// is the same one a sequential pass would have reported.
	let Steps:Vec<Step> =
		Files.par_iter().map(|(From, To)| One(From, To, Force)).collect();

	let mut Published = false;

	for Each in Steps {
		match Each {
			Step::Published => {
				Published = true;
			},

			Step::Unchanged => {},

			Step::Conflict => {
				return Step::Conflict;
			},

			Step::Refused(Reason) => {
				return Step::Refused(Reason);
			},
		}
	}

	match Published {
		true => Step::Published,

		false => Step::Unchanged,
	}
}
