//! # Fact::Scan::Cache::Key::Contribution: key of one file's collected rows
//!
//! ## Contract
//!
//! - `Fn(<Version>, <Relative>, <ContentSHA256>, <KindsSHA256>, <EnumsSHA256>)
//!   -> String`: SHA-256 over the schema, the `contribution` kind tag, the
//!   collector version, the walk-relative path, the file content SHA-256, the
//!   kinds digest and the enum-table digest, separated by NUL bytes.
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
	let Material = format!(
		"{}\0contribution\0{Version}\0{Relative}\0{Content_SHA256}\0{Kinds_SHA256}\0{Enums_SHA256}",
		super::super::Schema,
	);

	Hosted::Digest::Bytes::Fn(Material.as_bytes())
}
