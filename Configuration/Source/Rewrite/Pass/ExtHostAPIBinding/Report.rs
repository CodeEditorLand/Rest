//! # Rewrite::Pass::ExtHostAPIBinding::Report: what the extension-host API-binding pass wrote, skipped or refused

/// What the extension-host API-binding pass wrote, skipped or refused.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ExtHostAPIBindingReportRow {
	/// Modules whose bytes were changed.
	pub Written: Vec<std::path::PathBuf>,

	/// Modules already carrying Land's behavior or the marker.
	pub Unchanged: usize,

	/// Modules that could not be rewritten safely.
	pub Refused: Vec<String>,
}
