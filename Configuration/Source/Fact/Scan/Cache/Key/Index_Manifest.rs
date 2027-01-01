//! # Fact::Scan::Cache::Key::Index_Manifest: key of the indexed-path manifest
//!
//! ## Contract
//!
//! - `Fn(<Version>) -> String`: delegates to `Hosted::FactScan::Key::Of` with
//!   the shared schema, the `index-manifest` kind tag, the collector version
//!   and empty path and content digests, with no extras.
//! - The manifest lists the walk-relative paths that had a per-file index entry
//!   after the last scan, so the next scan detects paths that left the walk
//!   (removals) without enumerating every record in the cache database.
//!
//! ## Limits
//!
//! - One manifest record per collector generation; it is rewritten only when
//!   the indexed path set changes (a write of identical bytes is a no-op).

/// The cache key of the indexed-path manifest record.
pub fn Fn(Version:&str) -> String {

	Hosted::FactScan::Key::Of(
		super::super::Schema,

		"index-manifest",

		Version,

		"",

		"",

		&[],
	)
}
