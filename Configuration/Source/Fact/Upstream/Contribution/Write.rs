//! # Fact::Upstream::Contribution::Write: write the contribution fact
//!
//! ## Contract
//!
//! - `Fn(<Dir>, &Value) -> Result<usize, String>`: creates `<Dir>` when absent
//!   and writes `<Dir>/contributions.json` as pretty JSON; returns 1.
//! - Refuses an unwritable directory or file with `Err` naming the path
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Writes only the one table; other side passes own their files.

use std::path::Path;

/// Write `contributions.json` into `Dir`.
pub fn Fn(Dir:&Path, Value:&serde_json::Value) -> Result<usize, String> {
	std::fs::create_dir_all(Dir)
		.map_err(|Why| format!("fact tree dir {}: {Why}", Dir.display()))?;

	let Path = Dir.join("contributions.json");

	let Text = serde_json::to_string_pretty(Value).map_err(|Why| {
		format!("contributions fact {}: {Why}", Path.display())
	})?;

	std::fs::write(&Path, Text)
		.map_err(|Why| format!("fact tree write {}: {Why}", Path.display()))?;

	Ok(1)
}
