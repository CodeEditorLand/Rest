//! # Artifact: placing a provider module where the contract expects it
//!
//! ## Contract
//!
//! - `DataPrefix: &str`: the `data:text/javascript,` prefix that marks a
//!   candidate as an inline JavaScript body.
//! - `Candidate`: one source for one destination (`From`, `To`, `Recursive`,
//!   `Force`, `Exclude`).
//! - `Outcome`: what one candidate set realised (`Published`, `Unchanged`,
//!   `Missing`, `Conflict`, `Refused`).
//! - `Fn(&[Candidate]) -> Outcome`: realises the first candidate whose source
//!   exists - inline bodies through `Inline::Fn`, files and trees through
//!   `Realise::Fn`.
//! - `MUST` return `Missing` when no candidate source exists, and `MUST NOT`
//!   treat a differing destination that may not be overwritten as `Unchanged`
//!   (mechanism: `Outcome::Conflict`).
//! - Refuses an I/O error other than `NotFound` with `Outcome::Refused` and the
//!   cause (mechanism: `std::io::ErrorKind` match).
//!
//! ## Limits
//!
//! - `Force` is carried from the contract; when false, a differing destination
//!   is left untouched and reported as `Conflict`.
//! - Freshness by size and time is a fast path, not proof of content identity.
//!
//! Schema index: `Artifact` declares the candidate model and `Fn`, and five
//! children: `Inline`, `Copy`, `Realise`, `Place`, `Server`.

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
