//! # Bundle::Entry::With: set the module name
//!
//! ## Contract
//!
//! - `With(self, impl Into<String>) -> Self`: sets `ModuleName`.
//! - `MUST` keep `IsEntry` unchanged (mechanism: builder method).
//!
//! ## Limits
//!
//! - It does not check that `Source` exists on disk; the builder skips a
//!   missing entry when building.

impl BundleEntryRow {

	/// Set the module name this file exports under.
	pub fn With(mut self, Name: impl Into<String>) -> Self {
		self.ModuleName = Some(Name.into());

		self
	}
}

use super::BundleEntryRow;
