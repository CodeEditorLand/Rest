//! # Bundle::ResourceTable::Validate: structural validation of one table
//!
//! ## Contract
//!
//! - `Fn(&Table) -> Result<()>`: refuses a wrong schema, a row without a host,
//!   source or destination, a destination that is not root-relative (empty,
//!   absolute, backslash-separated or carrying an empty, `.` or `..` segment),
//!   a duplicate `(Host, Destination)` (exact or ASCII case-folded), a
//!   malformed SHA-256, or a `Count`/`TotalBytes`/`Digest` that does not match
//!   `Rows` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - It validates the document, not the files on disk; `Materialize` and the
//!   callers' own size checks prove presence.

/// Validate one resource table's structure, digest and duplicates.
pub fn Fn(Table:&Table) -> Result<()> {

	if Table.Schema != super::Model::SCHEMA {
		bail!(
			"resource table schema `{}` is not `{}`",

			Table.Schema,

			super::Model::SCHEMA
		);
	}

	let mut Seen:BTreeMap<String, &str> = BTreeMap::new();

	let mut Total:u64 = 0;

	for Row in &Table.Rows {
		if Row.Host.is_empty() {
			bail!("resource table row `{}` has no host", Row.Destination);
		}

		if Row.Source.is_empty() {
			bail!("resource table row `{}` has no source", Row.Destination);
		}

		if Row.Destination.is_empty()

			|| Row.Destination.contains('\\')

			|| Row.Destination.starts_with('/')

			|| Row
				.Destination
				.split('/')
				.any(|Part| Part.is_empty() || Part == "." || Part == "..")

		{
			bail!(
				"resource table destination `{}` is not root-relative",

				Row.Destination
			);
		}

		let Folded =
			format!("{}\0{}", Row.Host, Row.Destination).to_ascii_lowercase();

		if let Some(Previous) = Seen.insert(Folded, Row.Destination.as_str()) {
			bail!(
				"resource table destination `{}` on host `{}` collides with \
				 `{Previous}`",
				Row.Destination,

				Row.Host
			);
		}

		if let Some(Hash) = &Row.SHA256 {
			if !Hosted::Digest::Is_Canonical::Fn(Hash) {
				bail!(
					"resource table sha256 for `{}` is not lowercase SHA-256 hex",

					Row.Destination
				);
			}
		}

		Total = Total.saturating_add(Row.Bytes);
	}

	if Table.Rows.len() != Table.Count {
		bail!(
			"resource table count {} does not match {} row(s)",

			Table.Count,

			Table.Rows.len()
		);
	}

	if Total != Table.TotalBytes {
		bail!(
			"resource table totalBytes {} does not match row sum {Total}",

			Table.TotalBytes
		);
	}

	if Table.Digest != super::Digest::Fn(&Table.Rows) {
		bail!("resource table digest does not match its rows");
	}

	Ok(())
}

use std::collections::BTreeMap;

use anyhow::{Result, bail};

use super::Model::Table;
