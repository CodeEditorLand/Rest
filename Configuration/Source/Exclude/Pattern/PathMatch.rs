//! # Exclude::Pattern::PathMatch: match one path as a glob
//!
//! ## Contract
//!
//! - `Fn(<Module>, <Pattern>) -> bool`: splits both on `/` and matches with
//!   `Anchored`, so a pattern may start at any segment.
//! - `MUST` support `*` within a segment, `**` across segments and a trailing
//!   `*` segment as a subtree (mechanism: `Segments`/`Segment`).
//!
//! ## Limits
//!
//! - A trailing `*` segment matches a whole subtree (`dir/*` means everything
//!   under `dir`), broader than esbuild's single-segment `*`.

/// Whether one path matches one pattern.
///
/// `*` matches within a segment, `**` matches any number of segments, and a
/// trailing `*` segment matches a whole subtree; the pattern may start at any
/// segment of the path. `Exclude::Path` reports families and never deletes, so
/// a match is evidence rather than an action.
pub fn Fn(Module: &str, Pattern: &str) -> bool {
	let Segments: Vec<&str> =
		Module.split('/').filter(|Each| !Each.is_empty()).collect();

	let Wanted: Vec<&str> =
		Pattern.split('/').filter(|Each| !Each.is_empty()).collect();

	Anchored::Fn(&Segments, &Wanted)
}

use super::Anchored;
