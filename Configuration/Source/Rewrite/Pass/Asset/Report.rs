//! # Rewrite::Pass::Asset::Report: what the asset-scheme pass wrote

/// What the asset-scheme pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct AssetReportRow {
	/// The module whose bytes were changed.
	pub Written: Vec<PathBuf>,

	/// The module that already carried the marker (or lacked the original).
	pub Unchanged: usize,

	/// Write failures the pass refused to ignore.
	pub Refused: Vec<String>,
}

use std::path::{Path, PathBuf};
