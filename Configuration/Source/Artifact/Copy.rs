//! # Artifact::Copy: one file or one tree copied to its destination
//!
//! ## Contract
//!
//! - `Step`: what one copy step did (`Published`, `Unchanged`, `Conflict`,
//!   `Refused`).
//! - `NeedsCopy(&Path, &Path) -> bool`: whether the destination is absent, a
//!   different size, or older than the source; directories always need it.
//! - `One(&Path, &Path, bool) -> Step`: copies one file, creating its parent
//!   directory; returns `Unchanged` when `NeedsCopy` is false and `Conflict`
//!   when the destination exists and `Force` is false.
//! - `Tree(&Path, &Path, bool, &[String]) -> Step`: walks the source tree,
//!   skips entries matching a declared exclusion, creates the directories, and
//!   copies files in parallel, folding results in walk order.
//! - `MUST` report the same first conflict or refusal a sequential pass would
//!   have reported.
//! - Refuses an I/O failure with `Step::Refused` and the cause (mechanism:
//!   `Result` matched into `Step`).
//!
//! ## Limits
//!
//! - Freshness by size and time (`NeedsCopy`) is a fast path, not proof of
//!   content identity.
//! - Exclusions are declared patterns, not glob expressions: a plain string
//!   matches as a substring of the relative path, `*.ext` matches a file
//!   suffix, and `name/` matches one path segment (a directory or file named
//!   `name` at any depth).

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
	let SourceStat =
		R!(Take_Ok_Or(std::fs::metadata(Source), Each, _, return true));

	match SourceStat.is_dir() {
		true => {
			return true;
		},

		false => {},
	}

	let DestinationStat =
		R!(Take_Ok_Or(std::fs::metadata(Destination), Each, _, return true));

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
///
/// Three forms: `*.ext` matches a file name ending in `.ext`; `name/` matches
/// any path segment equal to `name`; anything else is a substring of the
/// slash-normalised relative path.
fn Excluded(Relative:&Path, Patterns:&[String]) -> bool {
	let Text = Relative.to_string_lossy().replace('\\', "/");

	Patterns.iter().any(|Each| {
		if Each.is_empty() {
			return false;
		}

		if let Some(Extension) = Each.strip_prefix("*.") {
			return Relative.file_name().is_some_and(|Name| {
				Name.to_string_lossy().ends_with(&format!(".{Extension}"))
			});
		}

		if let Some(Segment) = Each.strip_suffix('/') {
			return Relative
				.components()
				.any(|Part| Part.as_os_str() == Segment);
		}

		Text.contains(Each.as_str())
	})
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
		let Entry = R!(Take_Ok(Each, Each, Cause, {
			return Step::Refused(Cause.to_string());
		}));

		// The root names the tree, not an entry to copy. A pnpm package
		// directory is a symlink to the content-addressable store, and
		// `symlink_metadata` reports that root as a file even though WalkDir
		// descends through it. Copying the root as a file would try to copy a
		// directory onto the destination directory (access denied on Windows);
		// the child entries below already carry every directory and file.
		if Entry.depth() == 0 {
			continue;
		}

		let Relative =
			R!(Take_Ok(Entry.path().strip_prefix(Source), Each, Cause, {
				return Step::Refused(Cause.to_string());
			}));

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
