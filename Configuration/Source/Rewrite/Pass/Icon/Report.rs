//! # Rewrite::Pass::Icon::Report: what the workbench icon pass wrote

/// What the workbench icon pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct IconReportRow {
	/// The compiled-tree icon whose bytes were changed.
	pub Written: Vec<PathBuf>,

	/// The icon that already matched the prepared overlay (or was left alone).
	pub Unchanged: usize,

	/// Write failures the pass refused to ignore.
	pub Refused: Vec<String>,
}

use std::path::PathBuf;
