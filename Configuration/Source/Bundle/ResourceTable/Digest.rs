//! # Bundle::ResourceTable::Digest: canonical metadata digest of the rows
//!
//! ## Contract
//!
//! - `Fn(&[Row]) -> String`: lowercase SHA-256 over the canonical metadata line
//!   of every row in order - `Host`, `Source`, `Variant`, `Destination`,
//!   `Mode`, `Kind`, `MIME`, `Route`, `Bytes` and `SHA256` (or `-` when
//!   absent), NUL-separated and newline-terminated.
//!
//! ## Limits
//!
//! - Metadata only: the digest changes when a host, source, variant,
//!   destination, mode, classification, size or recorded content digest
//!   changes; it does not read the files.
//! - Callers pass rows already sorted by `(Host, Destination)`.

/// Lowercase SHA-256 of the canonical metadata lines of `Rows`.
pub(crate) fn Fn(Rows:&[Row]) -> String {

	let mut Material = String::new();

	for Row in Rows {
		Material.push_str(&Row.Host);

		Material.push('\0');

		Material.push_str(&Row.Source);

		Material.push('\0');

		Material.push_str(Row.Variant.As_Str());

		Material.push('\0');

		Material.push_str(&Row.Destination);

		Material.push('\0');

		Material.push_str(Row.Mode.As_Str());

		Material.push('\0');

		Material.push_str(&Row.Kind);

		Material.push('\0');

		Material.push_str(&Row.MIME);

		Material.push('\0');

		Material.push_str(&Row.Route);

		Material.push('\0');

		Material.push_str(&Row.Bytes.to_string());

		Material.push('\0');

		Material.push_str(Row.SHA256.as_deref().unwrap_or("-"));

		Material.push('\n');
	}

	Hosted::Digest::Bytes::Fn(Material.as_bytes())
}

use super::Model::Row;
