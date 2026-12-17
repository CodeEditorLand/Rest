//! # Artifact: placing a provider module where the contract expects it
//!
//! ## What this is
//!
//! A copy candidate is a destination and an ordered list of sources; the
//! first source that exists is realised at the destination. `Inline` writes a
//! `data:text/javascript,` body instead of reading a file; `Copy` copies one
//! file or one tree (skipping entries whose destination already matches by
//! size and time); `Realise` turns a chosen candidate into an outcome.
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
//!
//! ## Schema index
//!
//! `Artifact` declares the candidate model and `Fn`, and five children:
//! `Inline`, `Copy`, `Realise`, `Place`, `Server`.

use serde::Deserialize;

pub mod Copy;

pub mod Inline;

pub mod Place;

pub mod Realise;

pub mod Server;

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

	/// Substrings of a relative path that are never copied.
	///
	/// A recursive candidate copies a whole tree, and a tree usually carries
	/// more than the product needs: test suites, a bundled agent, perf
	/// fixtures. Excluding them here keeps the decision in the declaration
	/// instead of in a second copy command that does the same walk again.
	#[serde(default)]
	pub Exclude:Vec<String>,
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

/// Realise the first candidate whose source exists.
pub fn Fn(Candidates:&[Candidate]) -> Outcome {
	for Each in Candidates {
		match Each.From.starts_with(DataPrefix) {
			true => {
				return Inline::Fn(Each);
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

		return Realise::Fn(Each);
	}

	Outcome::Missing
}
