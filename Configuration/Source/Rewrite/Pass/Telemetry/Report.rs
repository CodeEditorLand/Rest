//! # Rewrite::Pass::Telemetry::Report

/// What the telemetry pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Struct {

	/// The module whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// The module that already carried the marker and guarded shapes (or had
	/// no owned telemetry shape).
	pub Unchanged:usize,
}

use std::path::{Path, PathBuf};
