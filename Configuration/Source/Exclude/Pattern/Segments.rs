//! # Exclude::Pattern::Segments: segment-wise glob matching
//!
//! ## Contract
//!
//! - `Fn(&[&str], &[&str]) -> bool`: segment-wise glob matching over `*`, `**`
//!   and a trailing `*` subtree.
//! - Runs a dynamic-programming table over pattern and module segments (no
//!   recursive backtracking); non-`**` segments go through `Segment::Fn`, which
//!   delegates to `Hosted::Glob`.
//!
//! ## Limits
//!
//! - A trailing `*` segment matches a whole subtree (`dir/*` means everything
//!   under `dir`), broader than esbuild's single-segment `*`.
//! - A trailing `*` segment is the subtree wildcard (it spans any remaining
//!   segments); a non-trailing `*` matches within one segment, and `**` spans
//!   zero or more segments.

/// Segment-wise glob matching.
pub(super) fn Fn(Module: &[&str], Pattern: &[&str]) -> bool {
	let Width = Pattern.len();

	let mut Current: Vec<bool> = vec![false; Width + 1];

	Current[0] = true;

	for Index in 1..=Width {
		if Is_Span(Pattern, Index) {
			Current[Index] = Current[Index - 1];
		}
	}

	let mut Next: Vec<bool> = vec![false; Width + 1];

	for Name in Module {
		Next[0] = false;

		for Index in 1..=Width {
			let Wanted = Pattern[Index - 1];

			Next[Index] = if Is_Span(Pattern, Index) {
				// Zero more segments (`Next[Index - 1]`) or one more segment
				// consumed by the same span (`Current[Index]`).
				Next[Index - 1] || Current[Index]
			} else {
				Current[Index - 1] && Segment::Fn(Name, Wanted)
			};
		}

		std::mem::swap(&mut Current, &mut Next);
	}

	Current[Width]
}

/// Whether the pattern segment at one-based `Index` spans any number of
/// module segments: `**` anywhere, or a trailing `*` (the historic subtree
/// wildcard: once the prefix matches, the rest of the module is owned).
fn Is_Span(Pattern: &[&str], Index: usize) -> bool {
	let Wanted = Pattern[Index - 1];

	Wanted == "**" || (Wanted == "*" && Index == Pattern.len())
}

use super::Segment;
