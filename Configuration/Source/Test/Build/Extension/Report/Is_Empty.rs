//! # Test::Build::Extension::Report::Is_Empty: whether the report carries no modules, fixtures or runner rows
//!
//! ## Contract
//!
//! - `Report::Is_Empty(&self) -> bool`: true when `Modules`, `Fixtures` and `Runner` are all empty.
//!
//! ## Limits
//!
//! - Generated rows count as modules.

impl Report {
	pub fn Is_Empty(&self) -> bool {
		self.Modules.is_empty()
			&& self.Fixtures.is_empty()
			&& self.Runner.is_empty()
	}
}

use super::Model::Struct as Report;
