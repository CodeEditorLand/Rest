//! # Compiler::Output::Write: the emitted module and its map on disk
//!
//! ## Contract
//!
//! - `Fn(Output, Code, Map) -> anyhow::Result<()>`: writes `Code` to `Output`
//!   and writes `Map` to `<Output>.map` when one is present, both through
//!   `Write!` (missing parents created, identical bytes skipped).
//! - `MUST` keep the map beside its module: the map is written under the
//!   module's own path with `.map` appended, the name the `sourceMappingURL`
//!   comment in the code points at (mechanism: shared base name).
//! - Refuses a silent write failure: `Write!` names the file in the error and
//!   delegates atomic replacement to `Hosted::File::Writes::WriteChanged` (mechanism:
//!   `anyhow::Result`/`?`).
//!
//! ## Limits
//!
//! - The code is written as given; `Write` neither appends nor checks the
//!   `sourceMappingURL` comment.
//! - A module written before the map write fails is left in place.

/// Write the module, and the map beside it when one was produced.
///
/// # Errors
///
/// Returns an error when either file cannot be written; `Write!` names the
/// file in the message.
pub fn Fn(
	Output: &Path,

	Code: &str,

	Map: &Option<String>,
) -> anyhow::Result<()> {
	Write!(Output, Code);

	match Map {
		Some(Each) => {
			Write!(&format!("{}.map", Output.display()), Each);
		},

		None => {},
	}

	Ok(())
}

use std::path::Path;
