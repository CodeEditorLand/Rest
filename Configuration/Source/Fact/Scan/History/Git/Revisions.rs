//! # Fact::Scan::History::Revisions: the git revisions of one file
//!
//! ## Contract
//!
//! - `Fn(<GitRoot>, <Path>) -> Result<Vec<Revision::Struct>, String>`: runs
//!   `git log --format=%H|%aI -- <Path>` in `<GitRoot>`, newest first, and
//!   parses each non-empty line as `(Rev, Date)`.
//! - Refuses a failed `git log` with the command's stderr (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Uses the process `git`; a shallow clone yields no revisions for older
//!   commits.
//! - A line without a `|` is skipped rather than refused.

/// Revisions of `Path` in `GitRoot`, newest first.
pub fn Fn(
	GitRoot:&Path,

	Path:&str,
) -> Result<Vec<super::super::Contract::Revision::Struct>, String> {

	let Out = Command::new("git")
		.args(["log", "--format=%H|%aI", "--", Path])
		.current_dir(GitRoot)
		.output()
		.map_err(|Each| format!("git log: {Each}"))?;

	if !Out.status.success() {
		return Err(format!(
			"git log {Path} failed: {}",

			String::from_utf8_lossy(&Out.stderr).trim()
		));
	}

	Ok(String::from_utf8_lossy(&Out.stdout)
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.filter_map(|Line| {
			let (Rev, Date) = Line.split_once('|')?;

			Some(super::super::Contract::Revision::Struct {
				Rev:Rev.to_string(),
				Date:Date.to_string(),
			})
		})
		.collect())
}

use std::{path::Path, process::Command};
