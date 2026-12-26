//! # Bundle::Workbench::Input::Find_Tree: resolve the compiled tree
//!
//! ## Contract
//!
//! - `Fn() -> Result<PathBuf>`: resolves the compiled tree from the working
//!   directory's known layouts.
//! - Refuses a missing tree with `Err` naming the tried paths (mechanism:
//!   `bail!`).
//!
//! ## Limits
//!
//! - It tries only the three declared layouts.

/// Resolve the compiled tree from the working directory's known layouts.
pub(in crate::Bundle::Workbench) fn Fn() -> Result<PathBuf> {

	let Cwd = std::env::current_dir()
		.map_err(|Each| anyhow!("working directory: {Each}"))?;

	let Candidates = [
		"../Rest/Target/Microsoft/VSCode/out",

		"Target/Microsoft/VSCode/out",

		"Element/Rest/Target/Microsoft/VSCode/out",
	];

	for Candidate in Candidates {
		let Path = Cwd.join(Candidate);

		if Path.is_dir() {
			return Ok(Path);
		}
	}

	bail!(
		"compiled workbench tree not found; tried {}",

		Candidates
			.iter()
			.map(|Each| Cwd.join(Each).display().to_string())
			.collect::<Vec<_>>()
			.join(", ")
	);
}

use std::path::PathBuf;

use anyhow::{Result, anyhow, bail};
