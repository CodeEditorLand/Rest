//! # Fact::Upstream::LifecyclePhase::Write: the reflected rows as a JSON table
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <Rows>) -> Result<usize, String>`: writes `<Rows>` to
//!   `<Dir>/lifecyclePhase.json` as pretty JSON and returns the row count.
//! - Refuses an unwritable directory or file as `Err` with the path in the
//!   message (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not sort or validate the rows; they are written as given.
//! - Creates the directory when absent.

/// Write the reflected rows to `<Dir>/lifecyclePhase.json`.
///
/// # Errors
///
/// Returns a message when the directory or table file cannot be written.
pub fn Fn(
	Dir:&Path,

	Rows:&[Common::LifecyclePhase::Row::Row],
) -> Result<usize, String> {

	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	std::fs::write(
		Dir.join("lifecyclePhase.json"),

		serde_json::to_string_pretty(Rows)
			.map_err(|Cause| format!("fact tree lifecyclePhase: {Cause}"))?,
	)
	.map_err(|Cause| format!("fact tree write lifecyclePhase: {Cause}"))?;

	Ok(Rows.len())
}

use std::path::Path;
