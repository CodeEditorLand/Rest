//! # Test::Build::Extension::Report::Generated: count generated rows
//!
//! ## Contract
//!
//! - `Report::Generated(&self) -> usize`: count of `Modules` rows with `Kind == "generated"`.
//!
//! ## Limits
//!
//! - Linear scan only.

impl Report {
	pub fn Generated(&self) -> usize {
		self.Modules.iter().filter(|Each| Each.Kind == "generated").count()
	}
}

use super::Model::Struct as Report;
