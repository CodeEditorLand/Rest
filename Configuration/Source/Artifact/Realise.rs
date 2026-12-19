//! # Artifact::Realise: one candidate, file or tree, realised
//!
//! ## Contract
//!
//! - `Fn(&Candidate) -> Outcome`: turns one candidate into an `Outcome` -
//!   recursive candidates through `Copy::Tree`, single-file candidates through
//!   `Copy::One` - mapping the copy `Step` onto `Outcome`.
//! - Refuses a copy conflict or refusal by carrying it as `Outcome::Conflict`
//!   or `Outcome::Refused` with the candidate (mechanism: `Copy::Step` match).
//!
//! ## Limits
//!
//! - It does not choose among candidates or check that the source exists;
//!   `Artifact::Fn` owns selection and `Copy` owns the filesystem checks.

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
