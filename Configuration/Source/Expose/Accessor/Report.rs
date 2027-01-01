//! # Expose::Accessor::Report: what the accessor file pass wrote

/// What the accessor file pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct AccessorReportRow {
	/// The accessor file whose bytes were changed.
	pub Written: Vec<PathBuf>,

	/// Whether the accessor file already held the compiled text.
	pub Unchanged: usize,

	/// Failures the pass refused to ignore.
	pub Refused: Vec<String>,
}

use std::path::PathBuf;
