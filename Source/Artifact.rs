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
//! - No candidate source exists: `Missing`, a requirement Maintain can
//!   reconcile, not an error to swallow.
//! - A destination that differs and may not be overwritten: `Conflict`, which
//!   is not `Unchanged` - the bytes are wrong, not current.
//! - An I/O failure: `Refused` with the cause, never "the source was absent".
//!
//! Implementation detail: `Force` is carried from the contract; when false, a
//! differing destination is left untouched and reported as `Conflict`.
//! Freshness by size and time is a fast path, not proof of content identity;
//! the artifact graph replaces it when digests are available.

use std::path::Path;

use serde::Deserialize;

pub mod Place;

/// The prefix that marks a candidate as an inline JavaScript body.
pub const DataPrefix:&str = "data:text/javascript,";

/// One source for one destination.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Candidate {
	/// A filesystem path, or a `data:text/javascript,` body.
	pub From:String,

	/// The destination path.
	pub To:String,

	/// Whether the source is a tree to copy rather than one file.
	pub Recursive:bool,

	/// Whether a differing destination may be overwritten.
	pub Force:bool,

	/// Whether this candidate is declared but deliberately not placed yet.
	///
	/// A placement that is understood and refused on purpose is different from
	/// one that was never written down: the record stays, the reason stays in
	/// the config, and `Place` reports it as skipped instead of failing.
	#[serde(default)]
	pub Skip:bool,
}

/// What one candidate set realised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The destination now holds the source bytes.
	Published(Candidate),

	/// The destination already held the source bytes.
	Unchanged(Candidate),

	/// No candidate source existed.
	Missing,

	/// The destination differs and the candidate may not overwrite it.
	Conflict(Candidate),

	/// The realisation failed.
	Refused(String),
}

/// What one copy step did.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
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

/// Realise the first candidate whose source exists.
pub fn Fn(Candidates:&[Candidate]) -> Outcome {
	for Each in Candidates {
		match Each.From.starts_with(DataPrefix) {
			true => {
				return Inline(Each);
			},

			false => {},
		}

		match std::fs::metadata(&Each.From) {
			Ok(_) => {},

			Err(Cause) => {
				match Cause.kind() == std::io::ErrorKind::NotFound {
					true => {
						continue;
					},

					false => {
						return Outcome::Refused(Cause.to_string());
					},
				}
			},
		}

		return Realise(Each);
	}

	Outcome::Missing
}

/// Write an inline body to the destination.
fn Inline(Each:&Candidate) -> Outcome {
	let Body = &Each.From[DataPrefix.len()..];

	let Destination = Path::new(&Each.To);

	match std::fs::read_to_string(Destination) {
		Ok(Current) => {
			match Current == Body {
				true => {
					return Outcome::Unchanged(Each.clone());
				},

				false => {},
			}
		},

		Err(Cause) => {
			match Cause.kind() == std::io::ErrorKind::NotFound {
				true => {},

				false => {
					return Outcome::Refused(Cause.to_string());
				},
			}
		},
	}

	let Result = Destination
		.parent()
		.map(|Parent| std::fs::create_dir_all(Parent))
		.unwrap_or(Ok(()))
		.and_then(|_| std::fs::write(Destination, Body));

	match Result {
		Ok(_) => Outcome::Published(Each.clone()),

		Err(Cause) => Outcome::Refused(Cause.to_string()),
	}
}

/// Copy one file, or one tree, to the destination.
fn Realise(Each:&Candidate) -> Outcome {
	let Result = match Each.Recursive {
		true => Tree(Path::new(&Each.From), Path::new(&Each.To), Each.Force),

		false => One(Path::new(&Each.From), Path::new(&Each.To), Each.Force),
	};

	match Result {
		Step::Published => Outcome::Published(Each.clone()),

		Step::Unchanged => Outcome::Unchanged(Each.clone()),

		Step::Conflict => Outcome::Conflict(Each.clone()),

		Step::Refused(Reason) => Outcome::Refused(Reason),
	}
}

/// Copy one file.
fn One(Source:&Path, Destination:&Path, Force:bool) -> Step {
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

/// Copy one tree, skipping entries the destination already matches.
fn Tree(Source:&Path, Destination:&Path, Force:bool) -> Step {
	let mut Published = false;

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

		match Entry.file_type().is_dir() {
			true => {
				match std::fs::create_dir_all(&Target) {
					Ok(_) => {},

					Err(Cause) => {
						return Step::Refused(Cause.to_string());
					},
				}
			},

			false => {
				match One(Entry.path(), &Target, Force) {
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
			},
		}
	}

	match Published {
		true => Step::Published,

		false => Step::Unchanged,
	}
}
