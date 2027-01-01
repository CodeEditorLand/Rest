//! # Substitute::Select: which contract owns this module
//!
//! ## Contract
//!
//! - `Fn(<Contracts>, <Module>) -> Selection`: selects the contract whose
//!   normalised `OriginalModule` equals the normalised `<Module>` or is a
//!   segment-boundary suffix of it.
//! - `ForServices::Fn(<Contracts>, <Services>) ->
//!   Vec<Type::Substitution::TypeSubstitution>`: an empty `<Services>` returns
//!   every contract; a non-empty one filters by `Service` token.
//! - `MUST` normalise backslashes and a leading `./` before comparison
//!   (mechanism: `Normalise`).
//! - Refuses a first-match-wins ambiguity: more than one matching contract is
//!   reported as `Selection::Ambiguous` with all matching identities
//!   (mechanism: `match` on the match count).
//!
//! ## Limits
//!
//! - Does not resolve an ambiguity; the caller must refuse or narrow the
//!   contract set.
//! - Matches module paths only; it does not inspect `Surface` or exports.

pub mod Selection;

pub mod Normalise;

pub mod ForServices;

/// Select the contract that owns `Module`, or report why none does.
pub fn Fn<'a>(
	Contracts: &'a [Type::Substitution::TypeSubstitution],

	Module: &str,
) -> Selection::SelectSelectionEnum<'a> {
	let Candidate = Normalise(Module);

	let Matches: Vec<&Type::Substitution::TypeSubstitution> = Contracts
		.iter()
		.filter(|Each| {
			let Original = Normalise(&Each.OriginalModule);

			match Original.is_empty() {
				true => false,

				false => {
					Candidate == Original
						|| (Candidate.len() > Original.len()
							&& Candidate.ends_with(Original.as_ref())
							&& Candidate.as_bytes()
								[Candidate.len() - Original.len() - 1]
								== b'/')
				},
			}
		})
		.collect();

	match Matches.len() {
		0 => Selection::SelectSelectionEnum::None,

		1 => Selection::SelectSelectionEnum::One(Matches[0]),

		_ => {
			Selection::SelectSelectionEnum::Ambiguous {
				Identities: Matches
					.iter()
					.map(|Each| Each.Identity.clone())
					.collect(),
			}
		},
	}
}

use crate::Substitute::{Select::Normalise::Fn as Normalise, Type};
