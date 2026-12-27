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
//! - `MUST` delegate wildcard matching to `Hosted::Glob` (cached compiled
//!   linear-time matchers) and segment/path traversal to dynamic programming,
//!   never recursive backtracking (mechanism: `Segment::Fn`, `Segments::Fn`).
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

pub mod Anchored;

pub mod EntryMatch;

pub mod Matches;

pub mod PathMatch;

pub mod Segment;

pub mod Segments;
