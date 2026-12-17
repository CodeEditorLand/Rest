//! # Artifact::Realise: one candidate, file or tree, realised
//!
//! ## What this is
//!
//! Turns one candidate into an `Outcome`: a recursive candidate through
//! `Copy::Tree`, a single-file candidate through `Copy::One`, mapping the
//! copy `Step` onto the public outcome.
//!
//! ## Why it exists
//!
//! `Artifact::Fn` picks the first candidate whose source exists; this is the
//! step that realises it, separate from the choice and from the copy so each
//! is readable on its own.
//!
//! ## What it refuses
//!
//! - A copy conflict or refusal: carried as `Conflict` / `Refused` with the
//!   candidate it belongs to.

use super::{Candidate, Copy, Outcome};

/// Copy one file, or one tree, to the destination.
pub fn Fn(Each:&Candidate) -> Outcome {
	let Result = match Each.Recursive {
		true => {
			Copy::Tree(
				std::path::Path::new(&Each.From),
				std::path::Path::new(&Each.To),
				Each.Force,
				&Each.Exclude,
			)
		},

		false => {
			Copy::One(
				std::path::Path::new(&Each.From),
				std::path::Path::new(&Each.To),
				Each.Force,
			)
		},
	};

	match Result {
		Copy::Step::Published => Outcome::Published(Each.clone()),

		Copy::Step::Unchanged => Outcome::Unchanged(Each.clone()),

		Copy::Step::Conflict => Outcome::Conflict(Each.clone()),

		Copy::Step::Refused(Reason) => Outcome::Refused(Reason),
	}
}
