//! # Server::Map: a map is a fact about the bytes it ships beside
//!
//! ## Contract
//!
//! - `Fn(&[PathBuf]) -> anyhow::Result<usize>`: for each rewritten module,
//!   removes the sibling `<module>.map` when present, removes a differently
//!   named map the module's trailing `sourceMappingURL` comment references when
//!   that reference stays inside the module's own directory and names a `.map`
//!   file, and strips a trailing `//# sourceMappingURL=` or `//@
//!   sourceMappingURL=` (or block) comment through `Strip::SourceMap::Fn`,
//!   returning the number of maps removed.
//! - `MUST` treat a missing map as the normal off state, not a defect
//!   (mechanism: the `ErrorKind::NotFound` match).
//! - `MUST` remove the comment once the referenced map is gone, so the module
//!   does not point at a missing file (mechanism: `Strip::SourceMap::Fn(&Text,
//!   false)` and `Write!`).
//! - `MUST` leave a comment that names a map outside the module's directory
//!   (`../`, an absolute path or a URL with a scheme) untouched, and MUST NOT
//!   remove a file outside that directory: only local relative `.map` paths are
//!   candidates (mechanism: `Reference` and `Local`).
//! - Refuses a map that cannot be removed, or a module that cannot be read or
//!   rewritten, as `Err` (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - Only the map beside each given module and the local `.map` file its
//!   trailing comment names are considered; an external URL or a path that
//!   climbs out of the module's directory is left in place.
//! - Counts removed maps only: a module whose comment was stripped without a
//!   map is not counted.
//!
//! Because: the compile writes a map that describes the text it produced, and
//! the transform pass (`Apply::Configured::Fn`) rewrites some of those modules
//! in place, so the map no longer describes the bytes on disk.

/// Drop the maps and the map comments of the rewritten modules.
///
/// # Errors
///
/// Returns an error when a map exists and cannot be removed, or when a module
/// cannot be read or written.
pub fn Fn(Written:&[PathBuf]) -> anyhow::Result<usize> {
	let mut Dropped = 0usize;

	for Module in Written {
		let Text = std::fs::read_to_string(Module).map_err(|Why| {
			anyhow::anyhow!("Cannot read {}: {}", Module.display(), Why)
		})?;

		let Sibling = PathBuf::from(format!("{}.map", Module.display()));

		if Remove(&Sibling)? {
			Dropped += 1;
		}

		let Keep = match Reference(&Text) {
			Some(Reference) => {
				match Local(Module, &Reference) {
					Some(Target) => {
						if Target != Sibling && Remove(&Target)? {
							Dropped += 1;
						}

						false
					},

					None => true,
				}
			},

			None => false,
		};

		if Keep {
			continue;
		}

		match crate::Strip::SourceMap::Fn(&Text, false) {
			Some(Each) => {
				Write!(Module, Each);
			},

			None => {},
		}
	}

	Ok(Dropped)
}

/// Remove one map file; a missing map is the normal off state.
///
/// Returns whether a file was removed.
fn Remove(Map:&PathBuf) -> anyhow::Result<bool> {
	match std::fs::remove_file(Map) {
		Ok(()) => Ok(true),

		Err(Why) => {
			match Why.kind() == std::io::ErrorKind::NotFound {
				true => Ok(false),

				false => {
					Err(anyhow::anyhow!(
						"Cannot remove {}: {}",
						Map.display(),
						Why
					))
				},
			}
		},
	}
}

/// The source-map URL a module's trailing comment names.
fn Reference(Text:&str) -> Option<String> {
	let Trimmed = Text.trim_end_matches(['\n', '\r']);

	let Last = Trimmed.rfind('\n').map(|Each| Each + 1).unwrap_or(0);

	let Line = Trimmed[Last..].trim();

	let Prefix = [
		"//# sourceMappingURL=",
		"//@ sourceMappingURL=",
		"/*# sourceMappingURL=",
		"/*@ sourceMappingURL=",
	];

	let Matched = Prefix.iter().any(|Each| Line.starts_with(*Each))
		&& (Line.starts_with("//") || Line.ends_with("*/"));

	if !Matched {
		return None;
	}

	let Value = Prefix
		.iter()
		.find_map(|Each| Line.strip_prefix(*Each))?
		.trim_end_matches("*/")
		.trim();

	match Value.is_empty() {
		true => None,

		false => Some(Value.to_string()),
	}
}

/// Resolve a local relative `.map` reference inside the module's directory.
///
/// Returns `None` for a URL with a scheme, an absolute path, a path that
/// climbs out of the module's directory, a non-`.map` target or an empty
/// reference, so such a reference is never removed.
fn Local(Module:&Path, Reference:&str) -> Option<PathBuf> {
	let Reference = Reference.split(['?', '#']).next().unwrap_or("").trim();

	if Reference.is_empty()
		|| Reference.contains('\0')
		|| Reference.starts_with('/')
		|| Reference.starts_with('\\')
	{
		return None;
	}

	// A scheme (`https:`, `data:`, `file:`) or a Windows drive prefix is not a
	// relative path inside the module's directory.
	if Reference.contains(':') {
		return None;
	}

	let Parent = Module.parent()?;

	let mut Target = Parent.to_path_buf();

	for Segment in Reference.split(['/', '\\']) {
		match Segment {
			"" | "." => {},

			".." => {
				return None;
			},

			Other => {
				Target.push(Other);
			},
		}
	}

	let Map = Target.extension().and_then(|Each| Each.to_str()) == Some("map");

	match Map {
		true => Some(Target),

		false => None,
	}
}

use std::path::{Path, PathBuf};

#[cfg(test)]
#[path = "Map/Tests.rs"]
mod Tests;
