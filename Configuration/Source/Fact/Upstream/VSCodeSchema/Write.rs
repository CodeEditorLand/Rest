//! # Fact::Upstream::VSCodeSchema::Write: write one pretty-printed JSON table
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <Name>, <Value>) -> Result<(), String>`: writes one
//!   pretty-printed JSON table into `Dir`, naming the table path on a failure.
//!
//! ## Limits
//!
//! - It does not create the directory; `Fn` does.

/// Write one pretty-printed JSON table into `Dir`.
pub(super) fn Fn<Data:serde::Serialize>(
	Dir:&Path,

	Name:&str,

	Value:&Data,
) -> Result<(), String> {
	let Out = Dir.join(Name);

	Hosted::File::WriteAtomic::Fn(
		&Out,
		&serde_json::to_string_pretty(Value)
			.map_err(|Cause| format!("fact tree {}: {Cause}", Out.display()))?,
	)
	.map_err(|Cause| format!("fact tree write {}: {Cause}", Out.display()))?;

	Ok(())
}

use std::path::Path;
