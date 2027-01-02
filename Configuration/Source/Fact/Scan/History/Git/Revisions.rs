//! # Fact::Scan::History::Revisions: the git revisions of one file
//!
//! ## Contract
//!
//! - `Fn(<GitRoot>, <Path>) -> Result<Vec<Revision::ContractRevision>,
//!   String>`: runs `git log --format=%H|%aI -- <Path>` in `<GitRoot>` through
//!   `Hosted::Process::Run::Block`, newest first, and parses each non-empty
//!   line as `(Rev, Date)`.
//! - Refuses a failed `git log` with the command's stderr (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Uses the process `git` through the shared Hosted process owner; a shallow
//!   clone yields no revisions for older commits.
//! - A line without a `|` is skipped rather than refused.
//! - The capture is unbounded (`usize::MAX`) to match the previous
//!   `std::process::Command::output()` behavior.

/// Revisions of `Path` in `GitRoot`, newest first.
pub fn Fn(
	GitRoot: &Path,

	Path: &str,
) -> Result<Vec<super::super::Contract::Revision::ContractRevision>, String> {
	let Specification = Hosted::Process::Specification::Specification::New("git")
		.With_Arguments(["log", "--format=%H|%aI", "--", Path])
		.With_WorkingDirectory(GitRoot)
		.With_OutputLimit(usize::MAX);

	let Cancel = Hosted::Process::Cancellation::New();

	let Out = Hosted::Process::Run::Block(&Specification, &Cancel)
		.map_err(|Cause| format!("git log: {Cause}"))?;

	if !Out.Success {
		return Err(format!(
			"git log {Path} failed: {}",
			Out.Stderr.Text().trim()
		));
	}

	Ok(Out.Stdout.Text()
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.filter_map(|Line| {
			let (Rev, Date) = Line.split_once('|')?;

			Some(super::super::Contract::Revision::ContractRevision {
				Rev: Rev.to_string(),
				Date: Date.to_string(),
			})
		})
		.collect())
}

use std::path::Path;
