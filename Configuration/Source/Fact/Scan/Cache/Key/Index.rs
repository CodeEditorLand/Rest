//! # Fact::Scan::Cache::Key::Index: path-keyed key of one file's scan index
//!
//! ## Contract
//!
//! - `Fn(<Version>, <Relative>) -> String`: delegates to
//!   `Hosted::FactScan::Key::Of` with the shared schema, the `index` kind tag,
//!   the collector version, the walk-relative path and an empty content digest
//!   (the indexed content SHA-256 lives in the record envelope), with no
//!   extras.
//! - `MUST` be keyed by path rather than content: the index is read before the
//!   file is read, so its trusted metadata `Stamp` (size, mtime, change/ctime,
//!   file id, volume, attributes) decides whether to read, hash and parse the
//!   file.
//!
//! ## Limits
//!
//! - The index entry is a path-to-metadata map entry; the content-addressed
//!   contribution and symbol records it points at keep their own keys.

/// The cache key of one file's per-file scan index entry.
pub fn Fn(Version:&str, Relative:&str) -> String {

	Hosted::FactScan::Key::Of(
		super::super::Schema,

		"index",

		Version,

		Relative,

		"",

		&[],
	)
}
