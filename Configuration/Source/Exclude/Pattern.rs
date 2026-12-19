//! # Exclude::Pattern: the glob matcher over module paths and entry names
//!
//! ## Contract
//!
//! - `Matches(<Module>, <Pattern>) -> bool`: normalises `\` to `/` and calls
//!   `PathMatch`.
//! - `PathMatch(<Module>, <Pattern>) -> bool`: splits both on `/` and matches
//!   with `Anchored`, so a pattern may start at any segment.
//! - `EntryMatch(<Module>, <Pattern>) -> bool`: compares the last path segment
//!   with the pattern's leading `/` trimmed.
//! - `MUST` support `*` within a segment, `**` across segments and a trailing
//!   `*` segment as a subtree (mechanism: `Segments`/`Segment`).
//! - `MUST NOT` panic on an empty pattern: `Anchored` answers `true` for it
//!   (mechanism: `Pattern.is_empty` guard).
//!
//! ## Limits
//!
//! - A trailing `*` segment matches a whole subtree (`dir/*` means everything
//!   under `dir`), broader than esbuild's single-segment `*`.
//! - Pattern syntax is not validated; every character other than `*` is
//!   literal.
//!
//! Because: the declared patterns are globs applied to trees they were not
//! always written against, so matching may start at any segment and stays
//! apart from the family list.

/// Whether one module path matches one pattern, as a glob.
pub fn Matches(Module:&str, Pattern:&str) -> bool {
	PathMatch(&Module.replace('\\', "/"), Pattern)
}

/// Whether one path matches one pattern.
///
/// `*` matches within a segment, `**` matches any number of segments, and a
/// trailing `*` segment matches a whole subtree; the pattern may start at any
/// segment of the path. `Exclude::Path` reports families and never deletes, so
/// a match is evidence rather than an action.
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
