//! # Exclude: the modules a product does not ship, as families of patterns
//!
//! ## What this is
//!
//! The families of exclusion patterns (`Exclusion`), the matcher that reads
//! them (`Pattern`), and the two questions over them: which family owns a
//! module path (`Path`), and which family a module's content names (`Content`).
//! A product names the families it does not ship; nothing is deleted by
//! pattern.
//!
//! ## Why it exists
//!
//! Output expressed exclusion as an esbuild glob per family and applied it
//! while walking the build. The patterns are the decision; the walk was only
//! how it was applied. Keeping them as data lets a product select a closure
//! instead of a filename test, and lets a content pattern - which is not a path
//! at all - be refused as an exclusion rather than silently treated as one.
//!
//! ## What it refuses
//!
//! - A content family matched against a path: `Path` answers nothing for those
//!   families, and `Content` needs the text.
//! - A wildcard that crosses a segment: a trailing `*` is a subtree prefix
//!   here, not a single-segment glob (see `Pattern::Segments`).
//!
//! ## Schema index
//!
//! `Exclude` declares `Kind`/`Exclusion`/`Path`/`Content` and two children:
//! `Family`, `Pattern`.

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
