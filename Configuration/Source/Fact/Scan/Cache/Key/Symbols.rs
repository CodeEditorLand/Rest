//! # Fact::Scan::Cache::Key::Symbols: key of one file's enum/const pairs
//!
//! ## Contract
//!
//! - `Fn(<Version>, <Relative>, <ContentSHA256>) -> String`: SHA-256 over the
//!   schema, the `symbols` kind tag, the collector version, the walk-relative
//!   path and the file content SHA-256, separated by NUL bytes.
//!
//! ## Limits
//!
//! - The symbol pre-pass does not depend on the fact kinds or on the other
//!   files, so neither is in this material.

/// The cache key of one file's extracted enum and const pairs.
pub fn Fn(Version:&str, Relative:&str, Content_SHA256:&str) -> String {
	let Material = format!(
		"{}\0symbols\0{Version}\0{Relative}\0{Content_SHA256}",
		super::super::Schema,
	);

	Hosted::Digest::Bytes::Fn(Material.as_bytes())
}
