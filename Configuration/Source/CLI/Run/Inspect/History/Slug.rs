//! # CLI::Run::Inspect::History::Slug: the filename slug of a repo-relative path
//!
//! ## Contract
//!
//! - `Fn(&str) -> String`: `/` -> `_`, extension stripped.
//!
//! ## Limits
//!
//! - It strips a leading `./` and only a suffix after the last dot.

/// The filename slug of a repo-relative path: `/` -> `_`, extension stripped.
pub(super) fn Fn(Path:&str) -> String {

	let Normalized = Path.trim_start_matches("./");

	let Stem = match Normalized.rsplit_once('.') {
		Some((Before, After)) if !After.contains('/') => Before,

		_ => Normalized,
	};

	Stem.replace('/', "_")
}
