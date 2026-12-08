//! # Substitute::Select: which contract owns this module
//!
//! ## What this is
//!
//! The module identity a contract names, matched against the path of a
//! candidate module, with ambiguity reported rather than resolved.
//!
//! ## Why it exists
//!
//! Output matched a module by testing a regular expression against the whole
//! emitted path, once per transform, for every file. The contract already
//! names its module, so the match is an equality on that name - and the
//! caller can index by it instead of asking every contract about every file.
//!
//! ## What it refuses
//!
//! - A regex match: a suffix test on a normalised path is the whole rule.
//! - A first-match-wins ambiguity: two contracts naming one module is a
//!   specification error, and the answer says so.
//! - A platform spelling: backslashes are normalised before comparison.
//!
//! Implementation detail: `Normalise` is the only place a separator is
//! rewritten, so `Fn` and the caller's index agree on one spelling.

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
fn Normalise(Module:&str) -> String {
	let Replaced = Module.replace('\\', "/");

	Replaced.trim_start_matches("./").to_string()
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
						|| Candidate.ends_with(&format!("/{}", Original))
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
