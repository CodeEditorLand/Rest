//! # Fact::Scan::Cache::Key::Symbols: key of one file's enum/const pairs
//!
//! ## Contract
//!
//! - `Fn(<Version>, <Relative>, <ContentSHA256>) -> String`: delegates to
//!   `Hosted::FactScan::Key::Of` with the shared schema, the `symbols` kind
//!   tag, the collector version, the walk-relative path and the file content
//!   SHA-256, with no extras.
//!
//! ## Limits
//!
//! - The symbol pre-pass does not depend on the fact kinds or on the other
//!   files, so neither is in this material.

/// The cache key of one file's extracted enum and const pairs.
pub fn Fn(Version:&str, Relative:&str, Content_SHA256:&str) -> String {

	Hosted::FactScan::Key::Of(
		super::super::Schema,

		"symbols",

		Version,

		Relative,

		Content_SHA256,

		&[],
	)
}
