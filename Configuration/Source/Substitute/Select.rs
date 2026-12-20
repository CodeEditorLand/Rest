//! # Substitute::Select: which contract owns this module
//!
//! ## Contract
//!
//! - `Fn(<Contracts>, <Module>) -> Selection`: selects the contract whose
//!   normalised `OriginalModule` equals the normalised `<Module>` or is a
//!   segment-boundary suffix of it.
//! - `ForServices(<Contracts>, <Services>) -> Vec<Type::Substitution>`: an
//!   empty `<Services>` returns every contract; a non-empty one filters by
//!   `Service` token.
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

use super::Type;

/// The answer to "which contract owns this module".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection<'a> {

	/// One contract owns the module.
	One(&'a Type::Substitution),

	/// No contract owns the module.
	None,

	/// More than one contract names the module.
	Ambiguous {
		/// The identities that matched, in registry order.
		Identities:Vec<String>,
	},
}

/// One spelling of a module path: forward slashes, no leading `./`.
fn Normalise(Module:&str) -> std::borrow::Cow<'_, str> {

	use std::borrow::Cow;

	let Replaced = if Module.contains('\\') {
		Cow::Owned(Module.replace('\\', "/"))
	} else {
		Cow::Borrowed(Module)
	};

	match Replaced.strip_prefix("./") {
		Some(Stripped) => Cow::Owned(Stripped.to_string()),

		None => Replaced,
	}
}

/// Select the contract that owns `Module`, or report why none does.
pub fn Fn<'a>(
	Contracts:&'a [Type::Substitution],

	Module:&str,
) -> Selection<'a> {

	let Candidate = Normalise(Module);

	let Matches:Vec<&Type::Substitution> = Contracts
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
		0 => Selection::None,

		1 => Selection::One(Matches[0]),

		_ => {
			Selection::Ambiguous {
				Identities:Matches
					.iter()
					.map(|Each| Each.Identity.clone())
					.collect(),
			}
		},
	}
}

/// The contracts whose service token is selected.
///
/// An empty selection means "every contract the caller supplied", which keeps a
/// standalone invocation working. A non-empty one is the product saying which
/// services it replaces, and the module locator is then only how Rest finds
/// them - not how the decision was made.
pub fn ForServices(
	Contracts:&[crate::Substitute::Type::Substitution],

	Services:&[&str],
) -> Vec<crate::Substitute::Type::Substitution> {

	match Services.is_empty() {
		true => Contracts.to_vec(),

		false => {
			Contracts
				.iter()
				.filter(|Each| Services.contains(&Each.Service))
				.cloned()
				.collect()
		},
	}
}
