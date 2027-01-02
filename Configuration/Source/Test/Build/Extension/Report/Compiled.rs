//! # Test::Build::Extension::Report::Compiled: count tests plus helpers
//!
//! ## Contract
//!
//! - `Report::Compiled(&self) -> usize`: `Tests() + Helpers()`.
//!
//! ## Limits
//!
//! - Generated rows are not counted.

impl Report {
	pub fn Compiled(&self) -> usize { self.Tests() + self.Helpers() }
}

use super::Model::Struct as Report;
