//! # Reach::Explore::Output::Render: render the exploration report text

/// Render the exploration report text (header, digest and body) without
/// writing or printing: the gate compares the committed `Explore.md` with
/// it.
///
/// # Errors
///
/// Returns the error from `Build` when the source base is missing.
pub fn Fn(Paths: &Layout::RestLayoutRow, Entries: &[&str]) -> Result<String> {
	Ok(Report(Paths, Entries)?.0)
}

use anyhow::Result;

use crate::Layout;
use super::Report::Fn as Report;
