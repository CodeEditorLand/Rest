//! # Fact::Scan::History::Blob: the blob text of one revision and its digest
//!
//! ## Contract
//!
//! - `Fn(<GitRoot>, <Path>, <Rev>) -> Result<(String, String), String>`: runs
//!   `git show <Rev>:<Path>` in `<GitRoot>` and returns the blob text and its
//!   SHA-256.
//! - Refuses a failed `git show` with the command's stderr (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - The blob is decoded as UTF-8 with lossy replacement.
//! - Reads one file at one revision; a tree or directory answers `Err`.

use std::path::Path;
use std::process::Command;

/// The blob text of `Path` at `Rev` and its SHA-256.
pub fn Fn(
	GitRoot:&Path,

	Path:&str,

	Rev:&str,
) -> Result<(String, String), String> {
	let Out = Command::new("git")
		.args(["show", &format!("{Rev}:{Path}")])
		.current_dir(GitRoot)
		.output()
		.map_err(|Each| format!("git show: {Each}"))?;

	if !Out.status.success() {
		return Err(format!(
			"git show {Rev}:{Path} failed: {}",
			String::from_utf8_lossy(&Out.stderr).trim()
		));
	}

	let Text = String::from_utf8_lossy(&Out.stdout).into_owned();

	let Blob = Projective::File::Digest_Of(&Text);

	Ok((Text, Blob))
}
