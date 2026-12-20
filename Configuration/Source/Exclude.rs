//! # Exclude: the modules a product does not ship, as families of patterns
//!
//! ## Contract
//!
//! - `Kind`: how a family matches: `Path` (path glob), `Entry` (file name) or
//!   `Content` (text in the module).
//! - `Exclusion`: one family with its `Identity`, `Kind` and `Patterns`.
//! - `Path(<Module>) -> Vec<Exclusion>`: the families whose path or entry
//!   patterns match `<Module>`, with `\` normalised to `/`.
//! - `Content(<Text>) -> Vec<Exclusion>`: the content families whose patterns
//!   appear in `<Text>`.
//! - `MUST` keep exclusion as data: nothing is deleted by pattern (mechanism:
//!   both functions only return family rows).
//!
//! ## Limits
//!
//! - `Path` never answers a `Content` family, and `Content` never answers a
//!   `Path` or `Entry` family.
//! - A trailing `*` segment is a subtree prefix, not a single-segment glob (see
//!   `Pattern::Segments`).
//!
//! Because: the patterns are the decision; keeping them as data lets a product
//! select a closure instead of a filename test.

pub mod Family;

pub mod Pattern;

/// How a family matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {

	/// Patterns are paths inside the module root.
	Path,

	/// Patterns are file names; the module's name must equal one.
	Entry,

	/// Patterns are text that must appear in the module.
	Content,
}

/// One exclusion family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exclusion {

	/// The family's name.
	pub Identity:&'static str,

	/// How its patterns match.
	pub Kind:Kind,

	/// The patterns the family declares.
	pub Patterns:&'static [&'static str],
}

/// The families that own a module path.
pub fn Path(Module:&str) -> Vec<Exclusion> {

	let Normalised = Module.replace('\\', "/");

	Family::Fn()
		.into_iter()
		.filter(|Each| {
			match Each.Kind {
				Kind::Path => {
					Each.Patterns
						.iter()
						.any(|Pattern| Pattern::PathMatch(&Normalised, Pattern))
				},

				Kind::Entry => {
					Each.Patterns.iter().any(|Pattern| {
						Pattern::EntryMatch(&Normalised, Pattern)
					})
				},

				Kind::Content => false,
			}
		})
		.collect()
}

/// The families whose content patterns appear in a module.
pub fn Content(Text:&str) -> Vec<Exclusion> {

	Family::Fn()
		.into_iter()
		.filter(|Each| {
			match Each.Kind {
				Kind::Content => {
					Each.Patterns.iter().any(|Pattern| Text.contains(Pattern))
				},

				_ => false,
			}
		})
		.collect()
}
