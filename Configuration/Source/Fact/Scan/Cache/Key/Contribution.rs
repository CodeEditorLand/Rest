//! # Fact::Scan::Cache::Key::Contribution: key of one file's collected rows
//!
//! ## Contract
//!
//! - `Fn(<Version>, <Relative>, <ContentSHA256>, <KindsSHA256>, <EnumsSHA256>)
//!   -> String`: delegates to `Hosted::FactScan::Key::Of` with the shared
//!   schema, the `contribution` kind tag, the collector version, the
//!   walk-relative path, the file content SHA-256 and the kinds and enum-table
//!   digests as ordered extras.
//!
//! ## Limits
//!
//! - Every input that changes what `Collect::Fn` returns is in the material.

/// The cache key of one file's collected contributions.
pub fn Fn(
	Version:&str,

	Relative:&str,

	Content_SHA256:&str,

	Kinds_SHA256:&str,

	Enums_SHA256:&str,
) -> String {

	Hosted::FactScan::Key::Of(
		super::super::Schema,

		"contribution",

		Version,

		Relative,

		Content_SHA256,

		&[Kinds_SHA256, Enums_SHA256],
	)
}
