//! # Test::Build::Extension::Report::Helpers: count the compiled helper rows
//!
//! ## Contract
//!
//! - `Report::Helpers(&self) -> usize`: count of `Modules` rows with `Kind == "helper"`.
//!
//! ## Limits
//!
//! - Linear scan only.

impl Report {
	pub fn Helpers(&self) -> usize {
		self.Modules.iter().filter(|Each| Each.Kind == "helper").count()
	}
}

use super::Model::Struct as Report;
