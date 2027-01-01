//! # Fact::Scan::History::Replay: one revision replayed end to end
//!
//! ## Contract
//!
//! - `Fn(<GitRoot>, <Path>, <Rev>, <Date>) -> Result<Receipt::ContractReceipt,
//!   String>`: reads the blob at `<Rev>` (`Blob::Fn`) and replays its text
//!   (`ReplayText::Fn`).
//! - Refuses a failed blob read with the git error (mechanism: `Result`/`?`).
//!
//! ## Limits
//!
//! - Replays one file at one revision; a range is `Run::Fn`'s job.
//! - Does not memoise: two calls read the same blob twice.

/// Replay one revision of `Path`.
pub fn Fn(
	GitRoot: &Path,

	Path: &str,

	Rev: &str,

	Date: &str,
) -> Result<super::super::Contract::Receipt::ContractReceipt, String> {
	let (Text, Blob) = super::super::Git::Blob::Fn(GitRoot, Path, Rev)?;

	Ok(super::ReplayText::Fn(Path, Rev, Date, &Text, &Blob))
}

use std::path::Path;
