//! # Exclude: the modules a product does not ship, as families of patterns
//!
//! ## What this is
//!
//! The matcher over `Families`'s fifteen declared families (name, matcher kind,
//! patterns, transcribed from Output's `ESBuild/Exclude/*.ts`): which family
//! owns a module path, and which family a module's content names. A product
//! names the families it does not ship; nothing is deleted by pattern.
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
//! - A wildcard that crosses a segment: `*` is a subtree prefix here, not a
//!   single-segment glob. That is broader than esbuild's `*` and matches the
//!   intent of every list below, which pairs `dir` with `dir/*`.

pub mod Families;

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
pub struct Family {
	/// The family's name.
	pub Identity:&'static str,

	/// How its patterns match.
	pub Kind:Kind,

	/// The patterns the family declares.
	pub Patterns:&'static [&'static str],
}

/// The families that own a module path.
pub fn Path(Module:&str) -> Vec<Family> {
	let Normalised = Module.replace('\\', "/");

	Families::Fn()
		.into_iter()
		.filter(|Each| {
			match Each.Kind {
				Kind::Path => {
					Each.Patterns
						.iter()
						.any(|Pattern| PathMatch(&Normalised, Pattern))
				},

				Kind::Entry => {
					Each.Patterns
						.iter()
						.any(|Pattern| EntryMatch(&Normalised, Pattern))
				},

				Kind::Content => false,
			}
		})
		.collect()
}

/// Whether one module path matches one pattern, as a glob.
pub fn Matches(Module:&str, Pattern:&str) -> bool {
	PathMatch(&Module.replace('\\', "/"), Pattern)
}

/// Whether one path matches one pattern.
///
/// The patterns are globs, not suffixes: `*` matches one path segment, `**`
/// matches any number of segments, and a pattern is anchored to the module root
/// only loosely - it may start at any segment, because the tree the pattern is
/// written against is not always the tree it is applied to.
///
/// The previous matcher understood only a trailing `/*` and treated every other
/// wildcard literally, so `**/test/**` and `electron-*` were inert: they
/// matched nothing while appearing to exclude something. Matching more is only
/// a change of evidence here - `Path` reports families, it never deletes - but
/// an inert pattern is worse than a broad one, because it reads as a decision.
fn PathMatch(Module:&str, Pattern:&str) -> bool {
	let Segments:Vec<&str> =
		Module.split('/').filter(|Each| !Each.is_empty()).collect();

	let Wanted:Vec<&str> =
		Pattern.split('/').filter(|Each| !Each.is_empty()).collect();

	Anchored(&Segments, &Wanted)
}

/// A pattern may begin at any segment of the module path.
fn Anchored(Module:&[&str], Pattern:&[&str]) -> bool {
	match Pattern.is_empty() {
		true => {
			return true;
		},

		false => {},
	}

	match Segments(Module, Pattern) {
		true => true,

		false => {
			match Module.is_empty() {
				true => false,

				false => Anchored(&Module[1..], Pattern),
			}
		},
	}
}

/// Segment-wise glob matching.
fn Segments(Module:&[&str], Pattern:&[&str]) -> bool {
	// A trailing `*` is a subtree in this data set: the historic patterns use
	// it to mean "everything under this directory", and reading it as one
	// segment would silently drop matches that were intended.
	if Pattern == ["*"] {
		return true;
	}

	match Pattern.first() {
		None => {
			return Module.is_empty();
		},

		Some(&"**") => {
			match Segments(Module, &Pattern[1..]) {
				true => true,

				false => {
					match Module.is_empty() {
						true => false,

						false => Segments(&Module[1..], Pattern),
					}
				},
			}
		},

		Some(Each) => {
			match Module.first() {
				None => false,

				Some(Name) => {
					Segment(Name, Each) && Segments(&Module[1..], &Pattern[1..])
				},
			}
		},
	}
}

/// Whether one segment matches one pattern segment, with `*` inside it.
fn Segment(Name:&str, Pattern:&str) -> bool {
	let Name:Vec<char> = Name.chars().collect();

	let Pattern:Vec<char> = Pattern.chars().collect();

	let mut At = 0usize;

	let mut Want = 0usize;

	let mut Star:Option<usize> = None;

	let mut Resume = 0usize;

	while At < Name.len() {
		match Pattern.get(Want) {
			Some('*') => {
				Star = Some(Want);

				Resume = At;

				Want += 1;
			},

			Some(Each) => {
				match *Each == Name[At] {
					true => {
						At += 1;

						Want += 1;
					},

					false => {
						match Star {
							Some(Back) => {
								Want = Back + 1;

								Resume += 1;

								At = Resume;
							},

							None => {
								return false;
							},
						}
					},
				}
			},

			None => {
				match Star {
					Some(Back) => {
						Want = Back + 1;

						Resume += 1;

						At = Resume;
					},

					None => {
						return false;
					},
				}
			},
		}
	}

	while Pattern.get(Want) == Some(&'*') {
		Want += 1;
	}

	Want == Pattern.len()
}

/// Whether one file name matches one entry pattern.
fn EntryMatch(Module:&str, Pattern:&str) -> bool {
	let Name = Module.rsplit('/').next().unwrap_or("");

	Name == Pattern.trim_start_matches('/')
}

/// The families whose content patterns appear in a module.
pub fn Content(Text:&str) -> Vec<Family> {
	Families::Fn()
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
