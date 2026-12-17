//! # Exclude::Pattern: the glob matcher over module paths and entry names
//!
//! ## What this is
//!
//! `Matches` (one module path against one glob), `PathMatch` (segment split +
//! `Anchored`), `Anchored` (a pattern may begin at any segment of the module
//! path), `Segments` (segment-wise matching with `**` and trailing `*`),
//! `Segment` (one segment with `*` inside it) and `EntryMatch` (the file name
//! against an entry pattern).
//!
//! ## Why it exists
//!
//! The patterns are globs, not suffixes: `*` matches within a segment, `**`
//! matches any number of segments, and a pattern is anchored to the module root
//! only loosely - it may start at any segment, because the tree the pattern is
//! written against is not always the tree it is applied to. Keeping the matcher
//! apart from the declared families means the family list can change without
//! touching how a pattern is read.
//!
//! ## What it refuses
//!
//! - A wildcard that crosses a segment at the pattern level: a trailing `*`
//!   segment is a subtree (`dir/*` means everything under `dir`), which is
//!   broader than esbuild's single-segment `*` and matches the intent of the
//!   declared lists.
//! - An empty pattern: `Anchored` answers true for it (it matches everything),
//!   never a panic.

/// Whether one module path matches one pattern, as a glob.
pub fn Matches(Module:&str, Pattern:&str) -> bool {
	PathMatch(&Module.replace('\\', "/"), Pattern)
}

/// Whether one path matches one pattern.
///
/// The previous matcher understood only a trailing `/*` and treated every other
/// wildcard literally, so `**/test/**` and `electron-*` were inert: they
/// matched nothing while appearing to exclude something. Matching more is only
/// a change of evidence here - `Exclude::Path` reports families, it never
/// deletes - but an inert pattern is worse than a broad one, because it reads
/// as a decision.
pub fn PathMatch(Module:&str, Pattern:&str) -> bool {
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
pub fn EntryMatch(Module:&str, Pattern:&str) -> bool {
	let Name = Module.rsplit('/').next().unwrap_or("");

	Name == Pattern.trim_start_matches('/')
}
