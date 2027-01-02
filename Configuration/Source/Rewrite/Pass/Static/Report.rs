//! # Rewrite::Pass::Static::Report: what the static-alias pass wrote

/// What the static-alias pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct StaticReportRow {
	/// The server module whose bytes were changed.
	pub Written: Vec<PathBuf>,

	/// The server module that already carried the marker or lacked the anchor.
	pub Unchanged: usize,

	/// Write failures the pass refused to ignore.
	pub Refused: Vec<String>,
}

use std::path::PathBuf;
