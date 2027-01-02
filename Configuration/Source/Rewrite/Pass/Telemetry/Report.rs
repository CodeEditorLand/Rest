//! # Rewrite::Pass::Telemetry::Report: what the telemetry pass wrote

/// What the telemetry pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct TelemetryReportRow {
	/// The module whose bytes were changed.
	pub Written: Vec<PathBuf>,

	/// The module that already carried the marker and guarded shapes (or had
	/// no owned telemetry shape).
	pub Unchanged: usize,

	/// Write failures the pass refused to ignore.
	pub Refused: Vec<String>,
}

use std::path::{Path, PathBuf};
