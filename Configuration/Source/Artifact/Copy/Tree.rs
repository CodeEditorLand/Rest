//! # Artifact::Copy::Tree: copy one tree
//!
//! ## Contract
//!
//! - `Fn(&Path, &Path, bool, &[String]) -> Step`: walks the source tree, skips
//!   entries matching a declared exclusion, creates the directories, and
//!   copies files in parallel, folding results in walk order.
//! - `MUST` report the same first conflict or refusal a sequential pass would
//!   have reported.
//! - Refuses an I/O failure with `Step::Refused` and the cause (mechanism:
//!   `Result` matched into `Step`).
//!
//! ## Limits
//!
//! - The root names the tree, not an entry to copy.

/// Copy one tree, skipping entries the destination already matches.
pub fn Fn(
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
		if Excluded::Fn(Relative, Exclude) {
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
		Files.par_iter().map(|(From, To)| One::Fn(From, To, Force)).collect();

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

use std::path::Path;

use rayon::prelude::*;

use super::Excluded;
use super::One;
use super::Step::Enum as Step;
