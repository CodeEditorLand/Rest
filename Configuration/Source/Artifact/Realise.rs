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

/// Copy one file, or one tree, to the destination.
pub fn Fn(Each: &Candidate) -> Outcome {

	match match Each.Recursive {
		true => {
			Copy::Tree::Fn(
				std::path::Path::new(&Each.From),

				std::path::Path::new(&Each.To),

				Each.Force,

				&Each.Exclude,
			)
		},

		false => {
			Copy::One::Fn(
				std::path::Path::new(&Each.From),

				std::path::Path::new(&Each.To),

				Each.Force,
			)
		},
	} {
		Copy::Step::CopyStepEnum::Published => Outcome::Published(Each.clone()),

		Copy::Step::CopyStepEnum::Unchanged => Outcome::Unchanged(Each.clone()),

		Copy::Step::CopyStepEnum::Conflict => Outcome::Conflict(Each.clone()),

		Copy::Step::CopyStepEnum::Refused(Reason) => Outcome::Refused(Reason),
	}
}

use super::{
	Copy,
	Model::{
		Candidate::ModelCandidateRow as Candidate,
		Outcome::ModelOutcomeEnum as Outcome,
	},
};
