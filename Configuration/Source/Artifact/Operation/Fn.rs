//! # Artifact::Operation::Fn: realise the first existing candidate
//!
//! ## Contract
//!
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

use super::super::Model::Candidate::Struct as Candidate;
use super::super::Model::DataPrefix;
use super::super::Model::Outcome::Enum as Outcome;
use super::super::Inline;
use super::super::Realise;

/// Realise the first candidate whose source exists.
pub fn Fn(Candidates:&[Candidate]) -> Outcome {
	for Each in Candidates {
		match Each.From.starts_with(DataPrefix::Const) {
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
