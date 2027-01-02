//! # Bundle::Workbench::Entry::Prepare_Entry: prepare the entry Rolldown reads
//!
//! ## Contract
//!
//! - `Fn(&Path, &str) -> Result<(PathBuf, Option<PathBuf>)>`: prepares the
//!   entry Rolldown reads; Electron and Sessions need a literal import of their
//!   workbench main.
//! - Refuses an unreadable entry or a failed rewrite/write as `Err` (mechanism:
//!   `anyhow::Result`).
//!
//! ## Limits
//!
//! - The transformed entry is a temporary sibling removed by the caller.

/// Prepare the entry Rolldown reads; Electron and Sessions need a literal
/// import of their workbench main.
pub(in crate::Bundle::Workbench) fn Fn(
	Entry_Path: &Path,

	Variant: &str,
) -> Result<(PathBuf, Option<PathBuf>)> {
	let Target = match Variant {
		"electron" => Some("../../../workbench/workbench.desktop.main.js"),

		"sessions" => Some("../sessions.desktop.main.js"),

		_ => None,
	};

	let Some(Target) = Target else {
		return Ok((Entry_Path.to_path_buf(), None));
	};

	let Text = Hosted::Scan::File::Text(Entry_Path).map_err(|Each| {
		anyhow!("entry read {}: {Each}", Entry_Path.display())
	})?;

	let Rewritten = Rewrite_Import::Fn(&Text, Target)
		.map_err(|Each| anyhow!("{}: {Each}", Entry_Path.display()))?;

	let Temp = Entry_Path.with_file_name(format!(
		".workbench.entry.{}.tmp.js",
		std::process::id()
	));

	Hosted::File::Writes::WriteAtomic::Fn(&Temp, &Rewritten).map_err(|Cause| {
		anyhow!("entry temp write {}: {Cause}", Temp.display())
	})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&Temp);

	Ok((Temp.clone(), Some(Temp)))
}

use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};

use super::Rewrite_Import;
