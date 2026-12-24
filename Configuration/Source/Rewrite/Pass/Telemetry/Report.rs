//! # Rewrite::Pass::Telemetry::Report

use std::path::Path;
use std::path::PathBuf;


/// What the telemetry pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Struct {
	/// The module whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// The module that already carried the marker (or had no endpoint).
	pub Unchanged:usize,
}
