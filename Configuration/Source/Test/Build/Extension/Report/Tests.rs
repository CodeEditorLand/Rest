//! # Test::Build::Extension::Report::Tests: count the compiled test rows
//!
//! ## Contract
//!
//! - `Report::Tests(&self) -> usize`: count of `Modules` rows with `Kind == "test"`.
//!
//! ## Limits
//!
//! - Linear scan only.

impl Report {
	pub fn Tests(&self) -> usize {
		self.Modules.iter().filter(|Each| Each.Kind == "test").count()
	}
}

use super::Model::Struct as Report;
