//! # Fact::Upstream::EffectClaims::Write: the reflected rows as a JSON table
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <Rows>) -> Result<usize, String>`: writes `<Rows>` to
//!   `<Dir>/effectClaims.json` as pretty JSON and returns the row count.
//! - Refuses an unwritable directory or file as `Err` with the path in the
//!   message (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not sort or validate the rows; they are written as given.
//! - Creates the directory when absent.

/// Write the reflected rows to `<Dir>/effectClaims.json`.
///
/// # Errors
///
/// Returns a message when the directory or table file cannot be written.
pub fn Fn(Dir:&Path, Rows:&[super::Row::Struct]) -> Result<usize, String> {

	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	std::fs::write(
		Dir.join("effectClaims.json"),

		serde_json::to_string_pretty(Rows)
			.map_err(|Cause| format!("fact tree effectClaims: {Cause}"))?,
	)
	.map_err(|Cause| format!("fact tree write effectClaims: {Cause}"))?;

	Ok(Rows.len())
}

use std::path::Path;
