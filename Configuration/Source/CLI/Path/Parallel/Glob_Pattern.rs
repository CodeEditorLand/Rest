//! # CLI::Path::Parallel::Glob_Pattern: whether the pattern is a glob
//!
//! ## Contract
//!
//! - `Fn(<Pattern>) -> bool`: true when the pattern contains a glob
//!   metacharacter (`*`, `?`, `[`, `{`).
//!
//! ## Limits
//!
//! - A plain suffix is not a glob.

/// Whether the pattern is a glob rather than a plain suffix.
pub(super) fn Fn(Pattern:&str) -> bool {

	Pattern.contains(['*', '?', '[', '{'])
}
