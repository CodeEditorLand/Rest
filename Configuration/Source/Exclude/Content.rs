//! # Exclude::Content: the families whose content patterns appear
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Vec<Exclusion>`: the content families whose patterns appear
//!   in `<Text>`.
//! - `MUST` keep exclusion as data: nothing is deleted by pattern (mechanism:
//!   it only returns family rows).
//!
//! ## Limits
//!
//! - It never answers a `Path` or `Entry` family.

/// The families whose content patterns appear in a module.
pub fn Fn(Text: &str) -> Vec<Exclusion> {
	Family::Fn()
		.into_iter()
		.filter(|Each| {
			match Each.Kind {
				Kind::Content => {
					Each.Patterns.iter().any(|Pattern| Text.contains(*Pattern))
				},

				_ => false,
			}
		})
		.collect()
}

use super::{
	Exclusion::ExcludeExclusion as Exclusion,
	Family,
	Kind::ExcludeKindEnum as Kind,
};
