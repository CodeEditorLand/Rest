//! # Fact::Scan::History::Blob: the blob text of one revision and its digest
//!
//! ## Contract
//!
//! - `Fn(<GitRoot>, <Path>, <Rev>) -> Result<(String, String), String>`: runs
//!   `git show <Rev>:<Path>` in `<GitRoot>` through
//!   `Hosted::Process::Run::Block` and returns the blob text and its SHA-256.
//! - Refuses a failed `git show` with the command's stderr (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - The blob is decoded as UTF-8 with lossy replacement; the capture is
//!   unbounded (`usize::MAX`) to match `std::process::Command::output()`.
//! - Reads one file at one revision; a tree or directory answers `Err`.

/// The blob text of `Path` at `Rev` and its SHA-256.
pub fn Fn(
	GitRoot: &Path,

	Path: &str,

	Rev: &str,
) -> Result<(String, String), String> {
	let Specification = Hosted::Process::Specification::Specification::New("git")
		.With_Arguments(["show".to_string(), format!("{Rev}:{Path}")])
		.With_WorkingDirectory(GitRoot)
		.With_OutputLimit(usize::MAX);

	let Cancel = Hosted::Process::Cancellation::New();

	let Out = Hosted::Process::Run::Block(&Specification, &Cancel)
		.map_err(|Cause| format!("git show: {Cause}"))?;

	if !Out.Success {
		return Err(format!(
			"git show {Rev}:{Path} failed: {}",
			Out.Stderr.Text().trim()
		));
	}

	let Text = Out.Stdout.Text();

	let Blob = Projective::File::Digest_Of::Fn(&Text);

	Ok((Text, Blob))
}

use std::path::Path;
