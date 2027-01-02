//! # Exclude::Path: the families that own a module path
//!
//! ## Contract
//!
//! - `Fn(<Module>) -> Vec<Exclusion>`: the families whose path or entry
//!   patterns match `<Module>`, with `\` normalised to `/`.
//! - `MUST` keep exclusion as data: nothing is deleted by pattern (mechanism:
//!   it only returns family rows).
//!
//! ## Limits
//!
//! - It never answers a `Content` family.

/// The families that own a module path.
pub fn Fn(Module: &str) -> Vec<Exclusion> {
	let Normalised = Spatial::Path::Slash::Fn(Module);

	Family::Fn()
		.into_iter()
		.filter(|Each| {
			match Each.Kind {
				Kind::Path => {
					Each.Patterns.iter().any(|Pattern| {
						Pattern::PathMatch::Fn(&Normalised, Pattern)
					})
				},

				Kind::Entry => {
					Each.Patterns.iter().any(|Pattern| {
						Pattern::EntryMatch::Fn(&Normalised, Pattern)
					})
				},

				Kind::Content => false,
			}
		})
		.collect()
}

use super::{
	Exclusion::ExcludeExclusion as Exclusion,
	Family,
	Kind::ExcludeKindEnum as Kind,
	Pattern,
};
