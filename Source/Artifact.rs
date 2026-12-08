//! # Artifact: placing a provider module where the contract expects it
//!
//! ## What this is
//!
//! A copy candidate is a destination and an ordered list of sources; the
//! first source that exists is realised at the destination. Recursive
//! candidates copy a tree and skip entries whose destination already matches
//! the source by size and time. A `data:text/javascript,` source is an inline
//! body, written instead of read.
//!
//! ## Why it exists
//!
//! Every substitution contract names a provider module, and something has to
//! put that module on disk before the re-export can resolve. Output did it
//! with seven copy plugins whose entry lists ran beside the contracts, so the
//! two could disagree. Here the placement is one mechanism, and the caller
//! derives the entry from the contract instead of maintaining a second list.
//!
//! ## What it refuses
//!
//! - A candidate set with no existing source: `Resolved` is `None`, and the
//!   caller decides whether that is fatal - the mechanism never guesses.
//! - An inline body that cannot be written: the error is returned, not
//!   swallowed.
//! - A freshness claim from timestamps alone: `NeedsCopy` is `rsync --quick`
//!   semantics, sound only for a tree whose mtimes move forward, and the
//!   artifact graph is what replaces it when content identity is available.
//!
//! Implementation detail: `Force` is carried from the contract; when false, a
//! differing destination is left untouched rather than overwritten. Output
//! passed `force` to `fs.cp` and never set it false, so this is the one place
//! the port narrows rather than copies the original behaviour.

use std::path::Path;

/// The prefix that marks a candidate as an inline JavaScript body.
pub const DataPrefix:&str = "data:text/javascript,";

/// One source for one destination.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
	/// A filesystem path, or a `data:text/javascript,` body.
	pub From:String,

	/// The destination path.
	pub To:String,

	/// Whether the source is a tree to copy rather than one file.
	pub Recursive:bool,

	/// Whether a differing destination may be overwritten.
	pub Force:bool,
}

/// What one candidate set realised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
	/// The candidate that was realised, if any.
	pub Resolved:Option<Candidate>,

	/// Why realisation failed, when it did.
	pub Error:Option<String>,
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

/// Realise the first candidate whose source exists.
pub fn Fn(Candidates:&[Candidate]) -> Outcome {
	for Each in Candidates {
		match Each.From.starts_with(DataPrefix) {
			true => {
				return Inline(Each);
			},

			false => {},
		}

		match Path::new(&Each.From).exists() {
			true => {},

			false => {
				continue;
			},
		}

		return Copy(Each);
	}

	Outcome {
		Resolved:None,

		Error:None,
	}
}

/// Write an inline body to the destination.
fn Inline(Each:&Candidate) -> Outcome {
	let Body = Each.From[DataPrefix.len()..].to_string();

	let Result = std::path::Path::new(&Each.To)
		.parent()
		.map(|Parent| std::fs::create_dir_all(Parent))
		.unwrap_or(Ok(()))
		.and_then(|_| std::fs::write(&Each.To, Body));

	match Result {
		Ok(_) => Outcome {
			Resolved:Some(Each.clone()),

			Error:None,
		},

		Err(Cause) => Outcome {
			Resolved:None,

			Error:Some(Cause.to_string()),
		},
	}
}

/// Copy one file, or one tree, to the destination.
fn Copy(Each:&Candidate) -> Outcome {
	let Result = match Each.Recursive {
		true => Tree(Path::new(&Each.From), Path::new(&Each.To), Each.Force),

		false => One(Path::new(&Each.From), Path::new(&Each.To), Each.Force),
	};

	match Result {
		Ok(_) => Outcome {
			Resolved:Some(Each.clone()),

			Error:None,
		},

		Err(Cause) => Outcome {
			Resolved:None,

			Error:Some(Cause),
		},
	}
}

/// Copy one file.
fn One(Source:&Path, Destination:&Path, Force:bool) -> Result<(), String> {
	match Destination.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent).map_err(|Each| Each.to_string())?;
		},

		None => {},
	}

	match NeedsCopy(Source, Destination) && (Force || !Destination.exists()) {
		true => {
			std::fs::copy(Source, Destination).map_err(|Each| Each.to_string())?;
		},

		false => {},
	}

	Ok(())
}

/// Copy one tree, skipping entries the destination already matches.
fn Tree(Source:&Path, Destination:&Path, Force:bool) -> Result<(), String> {
	for Each in walkdir::WalkDir::new(Source) {
		let Entry = Each.map_err(|Each| Each.to_string())?;

		let Relative = Entry
			.path()
			.strip_prefix(Source)
			.map_err(|Each| Each.to_string())?;

		let Target = Destination.join(Relative);

		match Entry.file_type().is_dir() {
			true => {
				std::fs::create_dir_all(&Target)
					.map_err(|Each| Each.to_string())?;
			},

			false => {
				One(Entry.path(), &Target, Force)?;
			},
		}
	}

	Ok(())
}
